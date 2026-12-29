//! Cross-module checks use independent MusicXML inputs so a common omission
//! in both halves of an internal round trip cannot make the test pass.
use crate::ir::{MusicDataElement, ScorePartwise};
use crate::musicxml::{emit, parse};
use crate::sexpr::{parse as parse_text, print_score};

fn score(header: &str, part: &str, measure: &str) -> ScorePartwise {
    let xml = format!(
        r#"<score-partwise version="4.0">{header}
        <part-list><score-part id="P1"><part-name>Flute</part-name>{part}</score-part></part-list>
        <part id="P1"><measure number="1">{measure}</measure></part></score-partwise>"#
    );
    parse(&xml).unwrap_or_else(|e| panic!("{e} in {xml}"))
}

fn note(detail: &str) -> ScorePartwise {
    score(
        "",
        "",
        &format!(
            "<note><pitch><step>F</step><octave>4</octave></pitch><duration>1</duration><type>quarter</type>{detail}</note>"
        ),
    )
}

fn printed(score: &ScorePartwise) -> String {
    let text = print_score(score);
    assert!(parse_text(&text).is_ok(), "invalid structural text {text}");
    text
}

fn check_mark_shapes(container: &str, names: &str) {
    for name in names.split_ascii_whitespace() {
        let attr = if name == "wavy-line" {
            r#" type="start""#
        } else {
            ""
        };
        let wrapped = |element: &str| {
            note(&format!(
                "<notations><{container}>{element}</{container}></notations>"
            ))
        };
        let short = wrapped(&format!("<{name}{attr}/>"));
        let long = wrapped(&format!("<{name}{attr}></{name}>"));
        assert_eq!(short, long, "empty-element syntax changed {name}");
        let text = printed(&short);
        assert!(
            text.contains(&format!("({name}")),
            "{name} absent in {text}"
        );
        let xml = emit(&short).unwrap();
        assert!(xml.contains(&format!("<{name}")), "{name} absent in {xml}");
        assert_eq!(parse(&xml).unwrap(), short, "{name}");
    }
}

#[test]
fn test_parse_ornaments_preserves_empty_and_paired_forms() {
    check_mark_shapes(
        "ornaments",
        "trill-mark turn delayed-turn inverted-turn delayed-inverted-turn vertical-turn inverted-vertical-turn mordent inverted-mordent shake wavy-line schleifer haydn",
    );
}

#[test]
fn test_parse_articulations_preserves_empty_and_paired_forms() {
    check_mark_shapes(
        "articulations",
        "accent strong-accent staccato tenuto detached-legato staccatissimo spiccato scoop plop doit falloff breath-mark caesura stress unstress soft-accent",
    );
}

#[test]
fn test_parse_technical_preserves_empty_and_paired_forms() {
    check_mark_shapes(
        "technical",
        "up-bow down-bow harmonic open-string thumb-position double-tongue triple-tongue stopped snap-pizzicato fingernails brass-bend flip smear open half-muted golpe",
    );
}

#[test]
fn test_parse_music_symbols_preserves_spelling() {
    for (tag, names) in [
        (
            "accidental",
            "sharp natural flat double-sharp sharp-sharp flat-flat natural-sharp natural-flat quarter-flat quarter-sharp three-quarters-flat three-quarters-sharp sharp-down sharp-up natural-down natural-up flat-down flat-up triple-sharp triple-flat slash-quarter-sharp slash-sharp slash-flat double-slash-flat sharp-1 sharp-2 sharp-3 sharp-5 flat-1 flat-2 flat-3 flat-4 sori koron other",
        ),
        (
            "notehead",
            "slash triangle diamond square cross x circle-x inverted_triangle arrow_down arrow_up circled slashed back_slashed normal cluster circle_dot left_triangle rectangle none do re mi fa fa_up so la ti other",
        ),
    ] {
        for value in names.split_ascii_whitespace() {
            let input = format!("<{tag}>{}</{tag}>", value.replace('_', " "));
            let s = note(&input);
            let xml = emit(&s).unwrap();
            assert!(xml.contains(&input), "lost {input} in {xml}");
            let text = printed(&s);
            assert!(
                text.contains(&value.replace('_', "-")),
                "lost {value} in {text}"
            );
        }
    }
}

#[test]
fn test_parse_instrument_metadata_survives_structural_printing() {
    let header = r#"<work><work-number>Op. 8</work-number><work-title>Morning</work-title></work>
        <movement-number>2</movement-number><movement-title>Flight</movement-title>
        <identification><creator type="composer">A &amp; B</creator><rights type="music">CC0</rights>
        <encoding><encoding-date>2026-01-01</encoding-date><encoder type="music">Duncan</encoder>
        <software>Fermata</software><encoding-description>Parts</encoding-description>
        <supports type="yes" element="print" attribute="new-page" value="yes"></supports></encoding>
        <source>Notebook</source><relation type="part">Set</relation>
        <miscellaneous><miscellaneous-field name="proof">first</miscellaneous-field></miscellaneous></identification>"#;
    let part = r#"<part-name-display><display-text>Fl.</display-text><accidental-text>sharp</accidental-text></part-name-display>
        <part-abbreviation>Flt.</part-abbreviation><part-abbreviation-display><display-text>Flute I</display-text></part-abbreviation-display>
        <group>Woodwinds</group>
        <score-instrument id="P1-I1"><instrument-name>Piccolo</instrument-name><instrument-abbreviation>Picc.</instrument-abbreviation>
        <instrument-sound>wind.flutes.piccolo</instrument-sound><ensemble>2</ensemble>
        <virtual-instrument><virtual-library>Concert</virtual-library><virtual-name>Small</virtual-name></virtual-instrument></score-instrument>
        <midi-device port="2" id="P1-I1">Synth</midi-device>
        <midi-instrument id="P1-I1"><midi-channel>4</midi-channel><midi-name>Lead</midi-name>
        <midi-bank>2</midi-bank><midi-program>73</midi-program><volume>65</volume><pan>-20</pan><elevation>5</elevation></midi-instrument>"#;
    let s = score(header, part, "<note><rest/><duration>1</duration></note>");
    let text = printed(&s);
    for term in [
        "Op. 8",
        "Morning",
        "Flight",
        "A & B",
        "Duncan",
        "Fermata",
        "new-page",
        "Notebook",
        "first",
        "Fl.",
        "Flt.",
        "Flute I",
        "Woodwinds",
        "Piccolo",
        "Picc.",
        "wind.flutes.piccolo",
        "Concert",
        "Small",
        "Synth",
        "Lead",
        "73",
        "-20",
    ] {
        assert!(text.contains(term), "{term} absent in {text}");
    }
    let xml = emit(&s).unwrap();
    assert_eq!(parse(&xml).unwrap().part_list, s.part_list);
}

#[test]
fn test_parse_directions_empty_forms_keep_semantics() {
    for tag in [
        r#"wedge type="crescendo""#,
        "segno",
        "coda",
        r#"pedal type="start""#,
        r#"octave-shift type="up" size="8""#,
        r#"dashes type="start""#,
        r#"bracket type="start" line-end="up""#,
    ] {
        let name = tag.split_ascii_whitespace().next().unwrap();
        let wrap = |element: &str| {
            score(
                "",
                "",
                &format!("<direction><direction-type>{element}</direction-type></direction>"),
            )
        };
        let short = wrap(&format!("<{tag}/>"));
        let long = wrap(&format!("<{tag}></{name}>"));
        assert_eq!(short, long, "{name}");
        assert!(matches!(
            &short.parts[0].measures[0].content[..],
            [MusicDataElement::Direction(_)]
        ));
        assert!(
            emit(&short).unwrap().contains(&format!("<{name}")),
            "{name}"
        );
        assert!(printed(&short).contains(&format!("({name}")), "{name}");
    }
}

fn assert_reemitted(s: &ScorePartwise, tags: &[&str]) {
    let xml = emit(s).unwrap();
    for tag in tags {
        assert!(xml.contains(&format!("<{tag}")), "lost {tag} in {xml}");
    }
    let again = parse(&xml).unwrap();
    assert_eq!(s.parts, again.parts);
    assert_eq!(printed(s), printed(&again));
}

#[test]
fn test_parse_measure_style_keeps_slashes_counts_and_stops() {
    for (name, style) in [
        (
            "multiple-rest",
            r#"<multiple-rest use-symbols="yes">8</multiple-rest>"#,
        ),
        (
            "measure-repeat",
            r#"<measure-repeat type="start" slashes="3"></measure-repeat>"#,
        ),
        ("measure-repeat", r#"<measure-repeat type="stop"/>"#),
        (
            "beat-repeat",
            r#"<beat-repeat type="start" slashes="1"></beat-repeat>"#,
        ),
        ("beat-repeat", r#"<beat-repeat type="stop"/>"#),
        ("slash", r#"<slash type="start" use-stems="no"></slash>"#),
        ("slash", r#"<slash type="stop"/>"#),
    ] {
        let s = score(
            "",
            "",
            &format!(
                r#"<attributes>
            <divisions>12</divisions><key><fifths>2</fifths><mode>minor</mode></key>
            <staff-details number="1"><staff-type>regular</staff-type><staff-lines>5</staff-lines><staff-tuning line="1"><tuning-step>F</tuning-step><tuning-alter>1</tuning-alter><tuning-octave>3</tuning-octave></staff-tuning></staff-details>
            <measure-style number="1">{style}</measure-style></attributes>"#
            ),
        );
        assert_reemitted(&s, &["staff-lines", "staff-tuning", "measure-style", name]);
        if style.contains("slashes=") {
            let attrs = emit(&s).unwrap();
            let expected = if name == "measure-repeat" {
                r#"slashes="3""#
            } else {
                r#"slashes="1""#
            };
            assert!(attrs.contains(expected), "{attrs}");
        }
        let text = printed(&s);
        assert!(
            text.contains("staff-tuning") && text.contains("measure-style"),
            "{text}"
        );
    }
}

#[test]
fn test_parse_lyric_extensions_keep_words_and_elisions() {
    for extend in [
        r#"<extend type="start"></extend>"#,
        r#"<extend type="start"/>"#,
    ] {
        let s = note(&format!(
            r#"<lyric number="2" name="verse" justify="left" placement="below">
            <syllabic>single</syllabic><text>dol</text><elision>‿</elision><syllabic>single</syllabic><text>ce</text>
            {extend}<end-line></end-line><end-paragraph/></lyric>"#
        ));
        let text = printed(&s);
        for token in [
            "verse",
            "dol",
            "‿",
            "ce",
            "extend",
            "end-line",
            "end-paragraph",
        ] {
            assert!(text.contains(token), "{token} absent from {text}");
        }
        assert_reemitted(
            &s,
            &["elision", "syllabic", "extend", "end-line", "end-paragraph"],
        );
    }
}

#[test]
fn test_parse_lyric_humming_laughing_keep_distinct_content() {
    for name in ["laughing", "humming"] {
        let short = note(&format!("<lyric><{name}/></lyric>"));
        let long = note(&format!("<lyric><{name}></{name}></lyric>"));
        assert_eq!(short, long);
        assert!(printed(&short).contains(name));
        assert_reemitted(&short, &[name]);
    }
}

#[test]
fn test_parse_direction_dynamics_keep_each_level() {
    for level in "p pp ppp pppp ppppp pppppp f ff fff ffff fffff ffffff mp mf sf sfp sfpp fp rf rfz sfz sffz fz n pf sfzp".split_ascii_whitespace() {
        let s=score("","",&format!(r#"<direction placement="above"><direction-type><dynamics><{level}/></dynamics></direction-type></direction>"#));
        assert_reemitted(&s,&[&format!("{level}/")]);
        assert!(printed(&s).contains(level));
    }
}

#[test]
fn test_parse_metronome_dotted_tempo_and_modulation() {
    for right in [
        "<per-minute>112</per-minute>",
        "<beat-unit>eighth</beat-unit><beat-unit-dot></beat-unit-dot>",
    ] {
        let s = score(
            "",
            "",
            &format!(
                r#"<direction placement="above"><direction-type>
            <metronome parentheses="yes"><beat-unit>quarter</beat-unit><beat-unit-dot></beat-unit-dot>{right}</metronome>
            </direction-type></direction>"#
            ),
        );
        assert_reemitted(&s, &["metronome", "beat-unit-dot"]);
        let text = printed(&s);
        assert!(
            text.contains("quarter") && (text.contains("112") || text.contains("eighth")),
            "{text}"
        );
    }
}

#[test]
fn test_parse_grace_keeps_timing_and_ties() {
    let s = score(
        "",
        "",
        r#"<note><grace slash="yes" steal-time-previous="12.5" steal-time-following="4"></grace>
        <pitch><step>G</step><octave>5</octave></pitch><tie type="start"></tie><type>16th</type>
        <dot placement="above"></dot><stem>up</stem><beam number="1">begin</beam></note>"#,
    );
    assert_reemitted(&s, &["grace", "tie", "beam", "dot"]);
}

#[test]
fn test_parse_tuplet_portions_and_technique_keep_values() {
    let s = note(
        r#"<notations><tuplet type="start" number="1" bracket="yes" show-number="both" show-type="both">
        <tuplet-actual><tuplet-number>3</tuplet-number><tuplet-type>eighth</tuplet-type><tuplet-dot/></tuplet-actual>
        <tuplet-normal><tuplet-number>2</tuplet-number><tuplet-type>quarter</tuplet-type></tuplet-normal></tuplet>
        <technical><harmonic><natural/><sounding-pitch/></harmonic><fingering>2</fingering><pluck>p</pluck>
        <fret>3</fret><string>2</string><hammer-on type="start">H</hammer-on><pull-off type="stop">P</pull-off>
        <tap>T</tap><heel substitution="yes"></heel><toe substitution="no"></toe>
        <bend><bend-alter>1</bend-alter><pre-bend/><with-bar>bar</with-bar></bend></technical>
        <slide number="1" type="start" line-type="dashed">Slide</slide>
        <other-notation type="single">Echo</other-notation></notations>"#,
    );
    assert_reemitted(
        &s,
        &[
            "tuplet-actual",
            "tuplet-normal",
            "tuplet-dot",
            "hammer-on",
            "pull-off",
            "heel",
            "toe",
            "bend-alter",
            "slide",
            "other-notation",
        ],
    );
}

#[test]
fn test_parse_score_layout_and_credits_preserve_content() {
    let header = r#"<defaults><scaling><millimeters>7</millimeters><tenths>40</tenths></scaling>
        <page-layout><page-height>1600</page-height><page-width>1200</page-width></page-layout>
        <system-layout><system-distance>80</system-distance><system-dividers><left-divider print-object="yes"></left-divider><right-divider print-object="no"></right-divider></system-dividers></system-layout>
        <staff-layout number="1"><staff-distance>55</staff-distance></staff-layout>
        <music-font font-family="Bravura"/><word-font font-family="Georgia"/>
        <lyric-font number="1" font-family="Times"/><lyric-language number="1" xml:lang="en"/></defaults>
        <credit page="1"><credit-type>title</credit-type><credit-words>Spring</credit-words></credit>
        <credit page="2"><credit-symbol>gClef</credit-symbol></credit>
        <credit page="3"><credit-image source="flute.png" type="image/png"></credit-image></credit>"#;
    let s = score(header, "", "<note><rest/><duration>4</duration></note>");
    assert_eq!(s.credits.len(), 3);
    let xml = emit(&s).unwrap();
    let again = parse(&xml).unwrap();
    assert_eq!(s.defaults, again.defaults);
    assert_eq!(s.credits, again.credits);
    for term in [
        "Spring",
        "gClef",
        "flute.png",
        "Bravura",
        "Georgia",
        "Times",
        "1600",
        "55",
    ] {
        assert!(printed(&s).contains(term), "{term}");
    }
}

#[test]
fn test_print_score_preserves_note_playback_and_display_fields() {
    let s = score(
        "",
        r#"<score-instrument id="P1-I1"><instrument-name>Flute</instrument-name></score-instrument>"#,
        r#"<note default-x="12" dynamics="73" end-dynamics="64" attack="-3" release="2" pizzicato="no" print-object="no">
        <rest/><duration>4</duration><instrument id="P1-I1"/><type size="cue">quarter</type></note>"#,
    );
    assert_reemitted(&s, &["instrument", "rest"]);
    let text = printed(&s);
    for field in [
        "default-x",
        ":dynamics 73",
        ":end-dynamics 64",
        ":attack -3",
        ":release 2",
        ":pizzicato",
        ":print-object",
        "(instrument",
        "cue",
    ] {
        assert!(text.contains(field), "{field} missing from {text}");
    }
}

#[test]
fn test_editorial_metadata_survives_typed_and_printed_paths() {
    use crate::ir::{Attributes, Backup, Barline, Forward, Note};
    use crate::sexpr::{FromSexpr, ToSexpr, print_sexpr};
    fn round_trip<T: FromSexpr + ToSexpr + std::fmt::Debug + PartialEq>(value: &T) {
        let text = print_sexpr(&value.to_sexpr());
        assert!(text.contains("editorial"), "{text}");
        let decoded = T::from_sexpr(&parse_text(&text).unwrap()).unwrap();
        assert_eq!(value, &decoded);
    }
    let s = score(
        "",
        "",
        r#"<attributes><footnote xml:lang="fr">Source A</footnote>
        <level reference="yes">source</level><divisions>4</divisions></attributes>
        <note><rest/><duration>4</duration><notations><footnote>Source B</footnote>
        <level reference="no">variant</level></notations></note><barline location="right"><bar-style>regular</bar-style></barline>"#,
    );
    let [
        MusicDataElement::Attributes(a),
        MusicDataElement::Note(n),
        MusicDataElement::Barline(b),
    ] = s.parts[0].measures[0].content.as_slice()
    else {
        panic!("unexpected measure contents")
    };
    round_trip::<Attributes>(a);
    round_trip::<Note>(n);
    let mut barline = (**b).clone();
    barline.editorial = a.editorial.clone();
    round_trip::<Barline>(&barline);
    round_trip(&Backup {
        duration: 4,
        editorial: a.editorial.clone(),
    });
    round_trip(&Forward {
        duration: 4,
        voice: Some("2".into()),
        staff: Some(1),
        editorial: a.editorial.clone(),
    });
    let text = printed(&s);
    assert!(
        text.contains("Source A") && text.contains("Source B") && text.contains("variant"),
        "{text}"
    );
}
