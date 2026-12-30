//! Editable import is deliberately conservative. Rebuild the score before
//! returning text, including an XML check for data the IR reader did not model.
use fermata::ir::{
    Attributes, MusicDataElement, Note, NoteContent, NoteTypeValue, PartListElement, ScorePartwise,
    StartStop,
    attributes::{ClefSign, KeyContent, Mode, TimeContent},
    notation::{ArticulationElement, NotationContent},
    note::PitchRestUnpitched,
};
use fermata::sexpr::{Sexpr, print_sexpr};
use quick_xml::{Reader, events::Event};

fn quoted(value: &str) -> String {
    print_sexpr(&Sexpr::String(value.to_owned()))
}

pub(super) fn editable(
    score: &ScorePartwise,
    xml: &str,
    key_policy: fermata::KeyPolicy,
) -> Result<String, String> {
    let mut source = String::from("(score");
    if let Some(title) = score.work.as_ref().and_then(|w| w.work_title.as_deref()) {
        source.push_str(&format!("\n  :title {}", quoted(title)));
    }
    if let Some(composer) = score
        .identification
        .iter()
        .flat_map(|i| &i.creators)
        .find(|c| c.r#type.as_deref() == Some("composer"))
    {
        source.push_str(&format!("\n  :composer {}", quoted(&composer.value)));
    }
    for part in &score.parts {
        let info = score
            .part_list
            .content
            .iter()
            .find_map(|entry| match entry {
                PartListElement::ScorePart(p) if p.id == part.id => Some(p),
                _ => None,
            })
            .ok_or_else(|| format!("no definition for part {}", part.id))?;
        source.push_str(&format!(
            "\n  (part :id {} :name {}",
            quoted(&part.id),
            quoted(&info.part_name.value)
        ));
        if let Some(abbr) = &info.part_abbreviation {
            source.push_str(&format!(" :abbr {}", quoted(&abbr.value)));
        }
        for measure in &part.measures {
            source.push_str("\n    (measure");
            append_measure(&mut source, &measure.content)
                .map_err(|e| format!("part {}, measure {}: {e}", part.id, measure.number))?;
            source.push(')');
        }
        source.push(')');
    }
    source.push(')');
    let rebuilt =
        fermata::lang::compile_with_key_policy(&source, key_policy).map_err(|e| e.to_string())?;
    let emitted = fermata::musicxml::emit(&rebuilt).map_err(|e| e.to_string())?;
    verify(xml, &emitted)?;
    Ok(source)
}

fn append_attributes(out: &mut String, attrs: &Attributes) -> Result<(), String> {
    const MAJOR: [&str; 15] = [
        "cb", "gb", "db", "ab", "eb", "bb", "f", "c", "g", "d", "a", "e", "b", "f#", "c#",
    ];
    const MINOR: [&str; 15] = [
        "ab", "eb", "bb", "f", "c", "g", "d", "a", "e", "b", "f#", "c#", "g#", "d#", "a#",
    ];
    for key in &attrs.keys {
        let KeyContent::Traditional(k) = &key.content else {
            return Err("nontraditional key".into());
        };
        let (names, mode) = match k.mode {
            Some(Mode::Major) | None => (&MAJOR, "major"),
            Some(Mode::Minor) => (&MINOR, "minor"),
            _ => return Err("unsupported key mode".into()),
        };
        let index = usize::try_from(i16::from(k.fifths) + 7).map_err(|_| "invalid key")?;
        let root = names.get(index).ok_or("invalid key")?;
        out.push_str(&format!("\n      (key {root} :{mode})"));
    }
    for time in &attrs.times {
        let TimeContent::Measured { signatures } = &time.content else {
            return Err("unmetered time".into());
        };
        for sig in signatures {
            let beats = sig.beats.parse::<u32>().map_err(|_| "unsupported beats")?;
            let unit = sig
                .beat_type
                .parse::<u32>()
                .map_err(|_| "unsupported beat type")?;
            out.push_str(&format!("\n      (time {beats} {unit})"));
        }
    }
    for clef in &attrs.clefs {
        let name = match (clef.sign, clef.line) {
            (ClefSign::G, Some(2)) => "treble",
            (ClefSign::F, Some(4)) => "bass",
            (ClefSign::C, Some(3)) => "alto",
            (ClefSign::C, Some(4)) => "tenor",
            _ => return Err("unsupported clef".into()),
        };
        out.push_str(&format!("\n      (clef :{name})"));
    }
    Ok(())
}

fn pitch(note: &Note) -> Result<Option<String>, String> {
    let NoteContent::Regular { full_note, .. } = &note.content else {
        return Err("grace or cue note".into());
    };
    match &full_note.content {
        PitchRestUnpitched::Rest(_) => Ok(None),
        PitchRestUnpitched::Unpitched(_) => Err("unpitched note".into()),
        PitchRestUnpitched::Pitch(p) => {
            let accidental = match p.alter.unwrap_or_default() {
                -2.0 => "bb",
                -1.0 => "b",
                0.0 => "",
                1.0 => "s",
                2.0 => "x",
                _ => return Err("unsupported alteration".into()),
            };
            let name = format!("{:?}", p.step).to_ascii_lowercase();
            Ok(Some(format!("{name}{accidental}{}", p.octave)))
        }
    }
}

fn append_measure(out: &mut String, content: &[MusicDataElement]) -> Result<(), String> {
    let mut iter = content.iter().peekable();
    let mut in_tuplet = false;
    while let Some(item) = iter.next() {
        match item {
            MusicDataElement::Attributes(attrs) => {
                append_attributes(out, attrs)?;
            }
            MusicDataElement::Note(note) => {
                let mut pitches = Vec::from_iter(pitch(note)?);
                while let Some(MusicDataElement::Note(next)) = iter.peek() {
                    if !matches!(&next.content, NoteContent::Regular {full_note, ..} if full_note.chord)
                    {
                        break;
                    }
                    pitches.push(pitch(next)?.ok_or("rest in chord")?);
                    iter.next();
                }
                out.push_str("\n      ");
                append_note(out, note, &pitches, &mut in_tuplet)?;
            }
            _ => return Err("unsupported measure element".into()),
        }
    }
    if in_tuplet {
        return Err("unterminated tuplet".into());
    }
    Ok(())
}

fn append_note(
    out: &mut String,
    note: &Note,
    pitches: &[String],
    in_tuplet: &mut bool,
) -> Result<(), String> {
    use NoteTypeValue::*;
    let duration = match note.r#type.as_ref().ok_or("missing note type")?.value {
        Whole => "w",
        Half => "h",
        Quarter => "q",
        Eighth => "8",
        N16th => "16",
        N32nd => "32",
        N64th => "64",
        N128th => "128",
        N256th => "256",
        N512th => "512",
        N1024th => "1024",
        _ => return Err("unsupported note type".into()),
    };
    let mut marks = String::new();
    let mut close_tuplet = false;
    for entry in note.notations.iter().flat_map(|n| &n.content) {
        match entry {
            NotationContent::Tuplet(t) if t.r#type == StartStop::Start => {
                if *in_tuplet || close_tuplet {
                    return Err("nested or overlapping tuplets".into());
                }
                *in_tuplet = true;
                let ratio = note
                    .time_modification
                    .as_ref()
                    .ok_or("missing tuplet ratio")?;
                out.push_str(&format!(
                    "(tuplet {}:{} ",
                    ratio.actual_notes, ratio.normal_notes
                ));
            }
            NotationContent::Tuplet(_) => {
                if !*in_tuplet {
                    return Err("unmatched tuplet stop".into());
                }
                *in_tuplet = false;
                close_tuplet = true;
            }
            NotationContent::Fermata(_) => marks.push_str(" :fermata"),
            NotationContent::Articulations(a) => {
                for mark in &a.content {
                    marks.push_str(match mark {
                        ArticulationElement::Staccato(_) => " :staccato",
                        ArticulationElement::Accent(_) => " :accent",
                        ArticulationElement::Tenuto(_) => " :tenuto",
                        _ => return Err("unsupported articulation".into()),
                    });
                }
            }
            _ => return Err("unsupported notation".into()),
        }
    }
    match pitches {
        [] => out.push_str("(rest"),
        [single] => out.push_str(&format!("(note {single}")),
        chord => out.push_str(&format!("(chord ({})", chord.join(" "))),
    }
    out.push_str(&format!(" :{duration}{}", ".".repeat(note.dots.len())));
    if let Some(v) = &note.voice {
        let voice = v.parse::<u32>().map_err(|_| "nonnumeric voice")?;
        out.push_str(&format!(" :voice {voice}"));
    }
    if let Some(staff) = note.staff {
        out.push_str(&format!(" :staff {staff}"));
    }
    out.push_str(&marks);
    out.push(')');
    if close_tuplet {
        out.push(')');
    }
    Ok(())
}

// Compare events in order. Only layout whitespace between tags and the XML
// prologue are optional. In particular, unknown elements and attributes must
// survive even if the parser silently skipped them. Compare durations in
// quarter notes, without rounding when the source uses different divisions.
fn events(xml: &str) -> impl Iterator<Item = Result<Event<'_>, String>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut after_end = false;
    std::iter::from_fn(move || {
        loop {
            let event = match reader.read_event() {
                Ok(Event::Eof) => return None,
                Ok(Event::Decl(_) | Event::DocType(_)) => continue,
                Ok(Event::Text(t))
                    if t.iter().all(u8::is_ascii_whitespace)
                        && (after_end
                            || reader.get_ref().starts_with(b"<")
                                && !reader.get_ref().starts_with(b"</")) =>
                {
                    continue;
                }
                Ok(e) => e,
                Err(e) => return Some(Err(e.to_string())),
            };
            after_end = matches!(event, Event::End(_));
            return Some(Ok(event));
        }
    })
}

fn verify(xml: &str, emitted: &str) -> Result<(), String> {
    let mut expected = events(emitted);
    let mut tag = String::new();
    let mut divisions = None;
    for event in events(xml) {
        let original = event?;
        let rebuilt = expected.next().ok_or("extra content after score")??;
        if let (Event::Text(a), Event::Text(b)) = (&original, &rebuilt) {
            if matches!(tag.as_str(), "divisions" | "duration") {
                let positive = |text: &[u8]| {
                    std::str::from_utf8(text)
                        .ok()
                        .and_then(|s| s.parse::<u64>().ok())
                        .filter(|&v| v > 0)
                        .map(u128::from)
                        .ok_or("expected positive divisions or duration")
                };
                let (a, b) = (positive(a)?, positive(b)?);
                if tag == "divisions" {
                    divisions = Some((a, b));
                    continue;
                }
                let (old, new) = divisions.ok_or("duration without divisions")?;
                if a * new == b * old {
                    continue;
                }
                return Err("duration changes at the output resolution".into());
            }
        }
        if original != rebuilt {
            return Err(format!("XML near <{tag}> cannot be reproduced exactly"));
        }
        if let Event::Start(start) = original {
            tag = String::from_utf8_lossy(start.name().as_ref()).into_owned();
            if tag == "part" {
                divisions = None;
            }
        }
    }
    if expected.next().is_some() {
        return Err("recompilation adds content".into());
    }
    Ok(())
}
