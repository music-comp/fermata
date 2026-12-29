//! Regression tests for language fidelity and source diagnostics.

use crate::ir::measure::MusicDataElement;
use crate::ir::note::NoteContent;
use crate::lang::{self, MeasureElement};
use crate::{CompileError, LyricSpec, Ornament, Syllabic};

fn duration(source: &str) -> u64 {
    let note = lang::compile_note_str(source).unwrap();
    match note.content {
        NoteContent::Regular { duration, .. } => duration,
        other => panic!("expected regular note, got {other:?}"),
    }
}

#[test]
fn test_duration_aliases_and_dots_preserve_timing() {
    for (form, expected, dots) in [
        ("(note c4)", 960, 0),
        ("(note c4 :q.)", 1440, 1),
        ("(note c4 q.)", 1440, 1),
        ("(note c4 :h..)", 3360, 2),
        ("(note c4 :512)", 8, 0),
        ("(note c4 :1024)", 4, 0),
        ("(note c4 :32nd)", 120, 0),
        ("(note c4 :voice 2)", 960, 0),
    ] {
        assert_eq!(duration(form), expected, "{form}");
        assert_eq!(
            lang::compile_note_str(form).unwrap().dots.len(),
            dots,
            "{form}"
        );
    }
}

#[test]
fn test_invalid_duration_all_forms_reject() {
    for form in [
        "(note c4 :bad)",
        "(rest :bad)",
        "(chord (c4 e4) :bad)",
        "(grace c4 :bad)",
        "(grace c4 :slash :duration :bad)",
    ] {
        let source = format!("(measure {form})");
        assert!(lang::compile_measure_str(&source).is_err(), "{form}");
    }
    let measure = lang::compile_measure_str(
        "(measure (rest :q.) (chord (c4 e4) :q.) (grace c4 :duration :q.))",
    )
    .unwrap();
    for element in measure.content {
        if let MusicDataElement::Note(note) = element {
            assert_eq!(note.dots.len(), 1);
        }
    }
}

#[test]
fn test_tuplet_event_timing_and_brackets_preserved() {
    for ratio in ["3:2", "3/2", "3 2"] {
        let source =
            format!("(measure (tuplet {ratio} (note c4 :8) (rest :8) (chord (e4 g4) :8)))");
        let measure = lang::compile_measure_str(&source).unwrap();
        let notes: Vec<_> = measure
            .content
            .iter()
            .filter_map(|e| match e {
                MusicDataElement::Note(n) => Some(n.as_ref()),
                _ => None,
            })
            .collect();
        assert_eq!(notes.len(), 4);
        for note in &notes {
            match note.content {
                NoteContent::Regular { duration, .. } => assert_eq!(duration, 320),
                ref other => panic!("{other:?}"),
            }
            assert_eq!(note.time_modification.as_ref().unwrap().actual_notes, 3);
        }
        let brackets = |note: &crate::ir::note::Note| {
            note.notations
                .iter()
                .flat_map(|n| &n.content)
                .filter(|n| matches!(n, crate::ir::notation::NotationContent::Tuplet(_)))
                .count()
        };
        assert_eq!(brackets(notes[0]), 1);
        assert_eq!(brackets(notes[2]), 1);
        assert_eq!(brackets(notes[3]), 0);
    }
    assert!(lang::compile_measure_str("(measure (tuplet 3 0 (note c4 :8)))").is_err());
    assert!(lang::compile_measure_str("(measure (tuplet 0 2 (note c4 :8)))").is_err());
}

#[test]
fn test_numbers_and_unicode_validate_at_boundaries() {
    for form in [
        "(note cé4 :q)",
        "(note c4 :voice 4294967296)",
        "(note c4 :staff 65536)",
        "(note c4 :staff 0)",
    ] {
        assert!(lang::compile_note_str(form).is_err(), "{form}");
    }
    assert!(lang::compile_note_str("(note c4 :staff 65535)").is_ok());
    let source = "(score :title \"é\" (part :piano (measure (note c4 :q)\n (note cé4 :q))))";
    let error = lang::compile_str(source).unwrap_err();
    match error {
        CompileError::WithSpan {
            span,
            source: error,
            ..
        } => {
            assert_eq!(&source[span.start..span.end], "cé4");
            assert_eq!((span.line, span.column), (2, 8));
            assert!(matches!(*error, CompileError::InvalidPitch(_)));
        }
        other => panic!("missing span: {other}"),
    }
}

#[test]
fn test_check_and_compile_share_semantic_validation() {
    let wrap = |form| format!("(score (part :piano (measure {form})))");
    assert!(lang::check(&wrap("(tempo q/120)")).is_err());
    assert!(lang::check(&wrap("(tempo \"Allegro\")")).is_ok());
    for form in ["(crescendo)", "(cresc)", "(decrescendo)", "(dim)"] {
        let score = lang::compile_str(&wrap(form)).unwrap();
        assert!(
            score.parts[0].measures[0]
                .content
                .iter()
                .any(|e| matches!(e, MusicDataElement::Direction(_)))
        );
    }
}

#[test]
fn test_attribute_order_and_initial_defaults_preserved() {
    let score = lang::compile_str(
        "(score (part :piano (measure (key g :major) (note c4 :q) (time 3 4) (note d4 :q))))",
    )
    .unwrap();
    let content = &score.parts[0].measures[0].content;
    match &content[0] {
        MusicDataElement::Attributes(a) => {
            assert_eq!(a.keys.len(), 1);
            assert_eq!(a.times.len(), 1);
            assert_eq!(a.clefs.len(), 1);
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(content[1], MusicDataElement::Note(_)));
    assert!(matches!(content[2], MusicDataElement::Attributes(_)));
    assert!(matches!(content[3], MusicDataElement::Note(_)));
}

#[test]
fn test_direct_lyric_and_chord_ornament_survive_xml() {
    let mut score =
        crate::parse("(score (part :piano (measure (note c4 :q) (chord (e4 g4) :q))))").unwrap();
    let content = &mut score.parts[0].measures[0].content;
    if let MeasureElement::Note(note) = &mut content[0] {
        note.lyric = Some(LyricSpec {
            text: "héllo & world".into(),
            syllabic: Syllabic::Begin,
            verse: Some(2),
        });
    } else {
        panic!("expected note");
    }
    if let MeasureElement::Chord(chord) = &mut content[1] {
        chord.ornaments.push(Ornament::Trill);
    } else {
        panic!("expected chord");
    }
    let ir = lang::compile_fermata_score(&score).unwrap();
    let xml = crate::musicxml::emit(&ir).unwrap();
    assert!(xml.contains("héllo &amp; world"), "{xml}");
    assert!(xml.contains("<syllabic>begin</syllabic>"), "{xml}");
    assert!(xml.contains("<trill-mark"), "{xml}");
}

#[test]
fn test_direct_invalid_attributes_and_standalone_marks_reject() {
    use crate::lang::attributes::{compile_clef_spec, compile_key_spec, compile_time_spec};
    assert!(
        compile_time_spec(&crate::TimeSpec::Simple {
            beats: 0,
            beat_type: 4
        })
        .is_err()
    );
    assert!(compile_time_spec(&crate::TimeSpec::Compound { signatures: vec![] }).is_err());
    assert!(
        compile_clef_spec(&crate::ClefSpec::Custom {
            sign: 'G',
            line: 0,
            octave_change: None
        })
        .is_err()
    );
    let key = crate::KeySpec {
        root: crate::PitchStep::C,
        root_alter: Some(crate::PitchAlter::QuarterSharp),
        mode: crate::Mode::Major,
    };
    assert!(compile_key_spec(&key).is_err());
}

#[test]
fn test_part_ids_avoid_explicit_and_reject_duplicates() {
    let mut score = crate::parse("(score (part :piano) (part :violin))").unwrap();
    score.parts[0].id = Some("P2".into());
    let ir = lang::compile_fermata_score(&score).unwrap();
    assert_eq!(ir.parts[0].id, "P2");
    assert_ne!(ir.parts[0].id, ir.parts[1].id);
    for (part, listed) in ir.parts.iter().zip(&ir.part_list.content) {
        match listed {
            crate::ir::part::PartListElement::ScorePart(p) => assert_eq!(p.id, part.id),
            other => panic!("{other:?}"),
        }
    }
    score.parts[1].id = Some("P2".into());
    assert!(lang::compile_fermata_score(&score).is_err());
}

#[test]
fn test_barline_endings_and_repeats_preserved() {
    use crate::ir::common::{BackwardForward, RightLeftMiddle, StartStopDiscontinue};
    let measure = lang::compile_measure_str(
        "(measure (barline :ending 1 :start) (note c4 :q) (barline :repeat-both))",
    )
    .unwrap();
    let bars: Vec<_> = measure
        .content
        .iter()
        .filter_map(|e| match e {
            MusicDataElement::Barline(b) => Some(b.as_ref()),
            _ => None,
        })
        .collect();
    assert_eq!(bars.len(), 3);
    assert_eq!(bars[0].location, Some(RightLeftMiddle::Left));
    assert_eq!(
        bars[0].repeat.as_ref().unwrap().direction,
        BackwardForward::Forward
    );
    let ending = bars[1].ending.as_ref().unwrap();
    assert_eq!(ending.number, "1");
    assert_eq!(ending.r#type, StartStopDiscontinue::Start);
    assert_eq!(bars[2].location, Some(RightLeftMiddle::Right));
    assert_eq!(
        bars[2].repeat.as_ref().unwrap().direction,
        BackwardForward::Backward
    );
}

#[test]
fn test_standalone_marks_reject_and_single_event_tuplet_brackets() {
    use crate::ir::common::StartStop;
    use crate::ir::notation::NotationContent;
    let mut score = crate::parse("(score (part :piano (measure (note c4 :q))))").unwrap();
    score.parts[0].measures[0]
        .content
        .push(MeasureElement::Slur(crate::SlurMark {
            action: StartStop::Start,
            number: 1,
        }));
    assert!(lang::compile_fermata_score(&score).is_err());
    let measure = lang::compile_measure_str("(measure (tuplet 3:2 (chord (c4 e4) :8)))").unwrap();
    let notes: Vec<_> = measure
        .content
        .iter()
        .filter_map(|e| match e {
            MusicDataElement::Note(n) => Some(n.as_ref()),
            _ => None,
        })
        .collect();
    let marks: Vec<_> = notes[0]
        .notations
        .iter()
        .flat_map(|n| &n.content)
        .filter_map(|n| match n {
            NotationContent::Tuplet(t) => Some(t.r#type),
            _ => None,
        })
        .collect();
    assert_eq!(marks, vec![StartStop::Start, StartStop::Stop]);
    assert!(notes[1].notations.is_empty());
}

#[test]
fn test_note_options_preserve_notation_and_reject_bad_values() {
    use crate::ir::notation::NotationContent;
    let note = lang::compile_note_str(
        "(note f#4 :8 :voice 3 :staff 2 :stem down :tie start :slur stop :staccato :accent :tenuto :marcato :staccatissimo :spiccato :trill :mordent :turn)",
    ).unwrap();
    assert_eq!(note.voice.as_deref(), Some("3"));
    assert_eq!(note.staff, Some(2));
    let contents: Vec<_> = note.notations.iter().flat_map(|n| &n.content).collect();
    assert!(
        contents
            .iter()
            .any(|n| matches!(n, NotationContent::Tied(_)))
    );
    assert!(
        contents
            .iter()
            .any(|n| matches!(n, NotationContent::Slur(_)))
    );
    assert!(
        contents
            .iter()
            .any(|n| matches!(n, NotationContent::Articulations(a) if a.content.len() == 6))
    );
    assert!(
        contents
            .iter()
            .any(|n| matches!(n, NotationContent::Ornaments(o) if o.content.len() == 3))
    );
    for source in [
        "(note)",
        "(note 4 :q)",
        "(note c4 :q :voice)",
        "(note c4 :q :staff)",
        "(note c4 :q :stem)",
        "(note c4 :q :stem sideways)",
        "(note c4 :q :tie)",
        "(note c4 :q :tie middle)",
        "(note c4 :q :slur)",
        "(note c4 :q :slur middle)",
        "(note c4 :q :voice -1)",
        "(note c4 :q :staff 65536)",
    ] {
        assert!(lang::compile_note_str(source).is_err(), "{source}");
    }
    let note = lang::compile_note_str(
        "(note c4 :q :voice 4294967295 :staff 65535 :stem up :tie stop :slur start)",
    )
    .unwrap();
    assert_eq!(note.voice.as_deref(), Some("4294967295"));
    assert_eq!(note.staff, Some(65535));
}

#[test]
fn test_rest_and_chord_options_validate_and_preserve() {
    for source in [
        "(measure (rest :q :voice))",
        "(measure (rest :q :staff))",
        "(measure (rest :q :staff 0))",
        "(measure (chord () :q))",
        "(measure (chord (c4 e4) :q :voice))",
        "(measure (chord (c4 e4) :q :staff))",
        "(measure (chord (c4 e4) :q :stem sideways))",
        "(measure (chord (c4 e4) :q :arpeggiate sideways))",
    ] {
        assert!(lang::compile_measure_str(source).is_err(), "{source}");
    }
    let measure = lang::compile_measure_str(
        "(measure (rest :h :voice 2 :staff 1 :measure) (chord (c4 e4) :q :voice 3 :staff 2 :stem up :arpeggiate up :staccato :accent :tenuto :marcato :staccatissimo :spiccato))",
    ).unwrap();
    let notes: Vec<_> = measure
        .content
        .iter()
        .filter_map(|e| match e {
            MusicDataElement::Note(n) => Some(n.as_ref()),
            _ => None,
        })
        .collect();
    assert_eq!(notes.len(), 3);
    assert_eq!(notes[0].voice.as_deref(), Some("2"));
    assert_eq!(notes[2].staff, Some(2));
    assert!(
        notes[1]
            .notations
            .iter()
            .flat_map(|n| &n.content)
            .any(|n| matches!(n, crate::ir::notation::NotationContent::Arpeggiate(_)))
    );
    for direction in ["down", "none"] {
        assert!(
            lang::compile_measure_str(&format!(
                "(measure (chord (c4 e4) :q :arpeggiate {direction}))"
            ))
            .is_ok()
        );
    }
}

#[test]
fn test_attributes_parse_boundaries_and_modes() {
    use crate::lang::attributes::{compile_clef, compile_key, compile_time};
    let parse = |s| crate::sexpr::parse(s).unwrap();
    for source in [
        "(key c :major)",
        "(key f# :minor)",
        "(key bb :dorian)",
        "(key en :ionian)",
        "(key cx :locrian)",
        "(key dbb :lydian)",
        "(key g :mixolydian)",
        "(key a :aeolian)",
        "(key e :phrygian)",
    ] {
        assert!(compile_key(&parse(source)).is_ok(), "{source}");
    }
    for source in [
        "(key)",
        "(key 4 :major)",
        "(key z :major)",
        "(key c! :major)",
        "(key c major)",
        "(key c :unknown)",
    ] {
        assert!(compile_key(&parse(source)).is_err(), "{source}");
    }
    for source in [
        "(time :common)",
        "(time :cut)",
        "(time :senza)",
        "(time 1 1)",
        "(time 255 255)",
    ] {
        assert!(compile_time(&parse(source)).is_ok(), "{source}");
    }
    for source in [
        "(time)",
        "(time :bad)",
        "(time 4)",
        "(time 0 4)",
        "(time 4 0)",
        "(time 256 4)",
        "(time 4 256)",
        "(time x 4)",
        "(time 4 x)",
    ] {
        assert!(compile_time(&parse(source)).is_err(), "{source}");
    }
    for name in [
        "treble",
        "bass",
        "alto",
        "tenor",
        "treble-8vb",
        "treble-8va",
        "bass-8vb",
        "bass-8va",
        "percussion",
        "tab",
    ] {
        assert!(
            compile_clef(&crate::sexpr::parse(&format!("(clef :{name})")).unwrap()).is_ok(),
            "{name}"
        );
    }
    for source in ["(clef)", "(clef treble)", "(clef :unknown)"] {
        assert!(compile_clef(&parse(source)).is_err(), "{source}");
    }
}

#[test]
fn test_direction_forms_validate_and_preserve_type() {
    use crate::lang::direction::{compile_direction, compile_tempo};
    for source in [
        "(rehearsal \"A\")",
        "(words \"dolce\")",
        "(segno)",
        "(coda)",
        "(pedal :start)",
        "(pedal :stop)",
        "(pedal :change)",
        "(pedal :continue)",
        "(pedal :sostenuto)",
    ] {
        let direction = compile_direction(&crate::sexpr::parse(source).unwrap()).unwrap();
        assert_eq!(direction.direction_types.len(), 1, "{source}");
    }
    for source in [
        "()",
        "(words)",
        "(words 4)",
        "(rehearsal)",
        "(rehearsal 4)",
        "(pedal)",
        "(pedal start)",
        "(pedal :bad)",
        "(unknown)",
    ] {
        assert!(
            compile_direction(&crate::sexpr::parse(source).unwrap()).is_err(),
            "{source}"
        );
    }
    for source in [
        "(tempo \"Allegro\")",
        "(tempo :q 120)",
        "(tempo :h. 60)",
        "(tempo :32nd 999)",
    ] {
        let direction = compile_tempo(&crate::sexpr::parse(source).unwrap()).unwrap();
        assert_eq!(direction.direction_types.len(), 1, "{source}");
    }
    for source in [
        "(tempo)",
        "(tempo :q)",
        "(tempo 120)",
        "(tempo :bad 120)",
        "(tempo :q 0)",
        "(tempo :q 1000)",
        "(tempo :q nope)",
    ] {
        assert!(
            compile_tempo(&crate::sexpr::parse(source).unwrap()).is_err(),
            "{source}"
        );
    }
}

#[test]
fn test_measure_directions_and_barlines_validate() {
    for form in [
        "(rehearsal \"A\")",
        "(words \"dolce\")",
        "(segno)",
        "(coda)",
        "(pedal :start)",
        "(pedal :stop)",
        "(barline)",
        "(barline :double)",
        "(barline :final)",
        "(barline :repeat-forward)",
        "(barline :repeat-backward)",
        "(barline :ending 2 :stop)",
        "(barline :ending 2 :discontinue)",
        "(backup 2)",
        "(forward 1)",
    ] {
        let measure = lang::compile_measure_str(&format!("(measure {form})")).unwrap();
        assert!(!measure.content.is_empty(), "{form}");
    }
    for form in [
        "(rehearsal)",
        "(rehearsal 1)",
        "(words)",
        "(words 1)",
        "(pedal)",
        "(pedal start)",
        "(pedal :bad)",
        "(barline :bad)",
        "(barline :ending)",
        "(barline :ending 0 :start)",
        "(barline :ending 256 :start)",
        "(barline :ending 1 :bad)",
        "(backup)",
        "(forward)",
        "(backup -1)",
    ] {
        assert!(
            lang::compile_measure_str(&format!("(measure {form})")).is_err(),
            "{form}"
        );
    }
    assert!(
        lang::compile_measure_str("(measure (future-form))")
            .unwrap()
            .content
            .is_empty()
    );
}

#[test]
fn test_direct_ornaments_and_articulations_survive() {
    use crate::ir::notation::NotationContent;
    use crate::lang::ast::Articulation;
    let mut score =
        crate::parse("(score (part :piano (measure (note c4 :q) (chord (e4 g4) :q))))").unwrap();
    let ornaments = vec![
        Ornament::Trill,
        Ornament::Mordent,
        Ornament::InvertedMordent,
        Ornament::Turn,
        Ornament::InvertedTurn,
        Ornament::DelayedTurn,
        Ornament::Shake,
        Ornament::Tremolo(3),
    ];
    let articulations = vec![
        Articulation::Staccato,
        Articulation::Staccatissimo,
        Articulation::Spiccato,
        Articulation::Accent,
        Articulation::StrongAccent,
        Articulation::Tenuto,
        Articulation::DetachedLegato,
        Articulation::BreathMark,
        Articulation::Caesura,
    ];
    let content = &mut score.parts[0].measures[0].content;
    if let MeasureElement::Note(note) = &mut content[0] {
        note.ornaments = ornaments.clone();
        note.articulations = articulations.clone();
    } else {
        panic!("expected note");
    }
    if let MeasureElement::Chord(chord) = &mut content[1] {
        chord.ornaments = ornaments;
        chord.articulations = articulations;
    } else {
        panic!("expected chord");
    }
    let score = lang::compile_fermata_score(&score).unwrap();
    for element in &score.parts[0].measures[0].content {
        if let MusicDataElement::Note(note) = element {
            let contents: Vec<_> = note.notations.iter().flat_map(|n| &n.content).collect();
            assert!(
                contents.iter().any(
                    |n| matches!(n, NotationContent::Articulations(a) if a.content.len() == 9)
                )
            );
        }
    }
}

#[test]
fn test_public_form_parsers_reject_wrong_heads_and_shapes() {
    use crate::lang::attributes::{compile_clef, compile_key, compile_time};
    use crate::lang::direction::{compile_direction, compile_dynamic, compile_tempo};
    use crate::lang::{
        chord::compile_chord,
        grace::compile_grace_note,
        note::{compile_note, compile_rest},
    };
    let parsers: &[fn(&crate::sexpr::Sexpr) -> bool] = &[
        |s| compile_clef(s).is_err(),
        |s| compile_key(s).is_err(),
        |s| compile_time(s).is_err(),
        |s| compile_direction(s).is_err(),
        |s| compile_dynamic(s).is_err(),
        |s| compile_tempo(s).is_err(),
        |s| compile_chord(s).is_err(),
        |s| compile_grace_note(s).is_err(),
        |s| compile_note(s).is_err(),
        |s| compile_rest(s).is_err(),
    ];
    for source in ["()", "42", "(wrong)", "(42)"] {
        let parsed = crate::sexpr::parse(source).unwrap();
        for rejects in parsers {
            assert!(rejects(&parsed), "{source}");
        }
    }
    for source in ["()", "42", "(wrong)", "(42)"] {
        let parsed = crate::sexpr::parse(source).unwrap();
        assert!(lang::measure::parse_measure_from_sexpr(&parsed, 1).is_err());
    }
}

#[test]
fn test_direct_compound_time_and_custom_clefs_validate() {
    use crate::lang::attributes::{compile_clef_spec, compile_time_spec};
    use crate::{ClefSpec, TimeSpec};
    assert!(
        compile_time_spec(&TimeSpec::Compound {
            signatures: vec![(2, 4), (3, 8)]
        })
        .is_ok()
    );
    for signatures in [vec![], vec![(0, 4)], vec![(2, 0)], vec![(2, 4), (0, 8)]] {
        assert!(compile_time_spec(&TimeSpec::Compound { signatures }).is_err());
    }
    for sign in ['G', 'F', 'C', 'g', 'f', 'c'] {
        for line in [1, 5] {
            assert!(
                compile_clef_spec(&ClefSpec::Custom {
                    sign,
                    line,
                    octave_change: Some(-1)
                })
                .is_ok()
            );
        }
    }
    for (sign, line) in [('X', 2), ('G', 0), ('F', 6)] {
        assert!(
            compile_clef_spec(&ClefSpec::Custom {
                sign,
                line,
                octave_change: None
            })
            .is_err()
        );
    }
}

#[test]
fn test_tuplet_malformed_and_direct_domains_reject() {
    use crate::lang::ast::FermataTuplet;
    use crate::lang::tuplet::{compile_fermata_tuplet, parse_tuplet_form};
    for form in [
        "(measure (tuplet))",
        "(measure (tuplet 3:0 (note c4 :8)))",
        "(measure (tuplet 1 (note c4 :8)))",
        "(measure (tuplet 3:2 (grace c4)))",
        "(measure (tuplet 3:2 (tuplet 3:2 (note c4 :8))))",
        "(measure (tuplet 4294967296 2 (note c4 :8)))",
    ] {
        assert!(lang::compile_measure_str(form).is_err(), "{form}");
    }
    for ratio in ["x:2", "3:x", "x/2", "3/x"] {
        let args = vec![crate::sexpr::Sexpr::Symbol(ratio.into())];
        assert!(parse_tuplet_form(&args).is_err(), "{ratio}");
    }
    for (actual, normal) in [(0, 2), (3, 0), (3, 2)] {
        assert!(
            compile_fermata_tuplet(&FermataTuplet {
                actual,
                normal,
                notes: vec![]
            })
            .is_err()
        );
    }
    let mut score = crate::parse("(score (part :piano (measure (note c4 :q))))").unwrap();
    let event = score.parts[0].measures[0].content.remove(0);
    let mut tuplet = FermataTuplet {
        actual: 3,
        normal: 2,
        notes: vec![event],
    };
    assert!(compile_fermata_tuplet(&tuplet).is_ok());
    tuplet.notes = vec![MeasureElement::Tuplet(tuplet.clone())];
    assert!(compile_fermata_tuplet(&tuplet).is_err());
}

#[test]
fn test_error_spans_select_offending_values_after_unicode() {
    for (form, token) in [
        ("(note c4 :bad)", ":bad"),
        ("(note c4 :staff 65536)", "65536"),
        ("(note c4 :voice 4294967296)", "4294967296"),
        ("(chord (c4 cé4) :q)", "cé4"),
    ] {
        let source = format!("(score :title \"éé\" (part :piano (measure (note c4 :q)\n {form})))");
        let error = lang::compile_str(&source).unwrap_err();
        match error {
            CompileError::WithSpan { span, .. } => {
                assert_eq!(&source[span.start..span.end], token, "{form}");
                assert_eq!(span.line, 2);
            }
            other => panic!("{form}: {other}"),
        }
    }
}

#[test]
fn test_error_spans_follow_only_interpreted_forms() {
    let source = "(score (ignored (note z4 :q)) (part :piano (measure (note z4 :q))))";
    let assert_location = |error: CompileError,
                           source: &str,
                           range: std::ops::Range<usize>,
                           line,
                           column| {
        match error {
            CompileError::WithSpan {
                span,
                source: inner,
                ..
            } => {
                assert_eq!(span.start..span.end, range);
                assert_eq!((span.line, span.column), (line, column));
                assert_eq!(&source[span.start..span.end], "z4");
                assert!(matches!(*inner, CompileError::InvalidPitch(_)));
            }
            other => panic!("expected source span, got {other}"),
        }
    };
    assert_location(
        lang::compile_str(source).unwrap_err(),
        source,
        58..60,
        1,
        59,
    );
    assert_location(lang::check(source).unwrap_err(), source, 58..60, 1, 59);
    assert_location(crate::parse(source).unwrap_err(), source, 58..60, 1, 59);

    let source = "(score :title \"é🎵\"\n (ignored (note z4 :q))\n (part :piano (ignored (note z4 :q)) (measure (ignored (note z4 :q)) (note z4 :q))))";
    let start = source.rfind("z4").unwrap();
    let line_start = source[..start].rfind('\n').unwrap() + 1;
    let column = source[line_start..start].chars().count() + 1;
    assert_location(
        lang::compile_str(source).unwrap_err(),
        source,
        start..start + 2,
        3,
        column,
    );
    assert!(lang::check("(score (ignored (note z4 :q)) (part :piano (measure (ignored (note z4 :q)) (note c4 :q))))").is_ok());
    assert!(lang::compile_str("(score (part :piano (measure (note").is_err());
}

#[test]
fn test_tuplet_child_error_locations_follow_consumed_ratio() {
    fn check_location(
        error: CompileError,
        source: &str,
        expected: std::ops::Range<usize>,
        line: usize,
        column: usize,
    ) {
        match error {
            CompileError::WithSpan {
                span,
                source: inner,
                ..
            } => {
                assert_eq!(span.start..span.end, expected);
                assert_eq!((span.line, span.column), (line, column));
                assert_eq!(&source[span.start..span.end], "z4");
                assert!(matches!(*inner, CompileError::InvalidPitch(_)));
            }
            other => panic!("expected source span, got {other}"),
        }
    }
    let source = "(score (part :piano (measure (tuplet 3:2 (note c4 :8) (note z4 :8)))))";
    check_location(
        lang::compile_str(source).unwrap_err(),
        source,
        60..62,
        1,
        61,
    );
    check_location(lang::check(source).unwrap_err(), source, 60..62, 1, 61);
    check_location(crate::parse(source).unwrap_err(), source, 60..62, 1, 61);

    for ratio in ["3:2", "3/2", "3 2"] {
        let source = format!(
            "(score :title \"é🎵\"\n (ignored (note z4 :8))\n (part :piano (measure (tuplet {ratio} (rest :8) (chord (c4 e4) :8) (note z4 :8)))))"
        );
        let start = source.rfind("z4").unwrap();
        let line_start = source[..start].rfind('\n').unwrap() + 1;
        let column = source[line_start..start].chars().count() + 1;
        check_location(
            lang::compile_str(&source).unwrap_err(),
            &source,
            start..start + 2,
            3,
            column,
        );
        let valid = format!("(measure (tuplet {ratio} (rest :8) (chord (c4 e4) :8) (note g4 :8)))");
        assert!(lang::compile_measure_str(&valid).is_ok(), "{ratio}");
    }
    assert!(lang::compile_measure_str("(measure (tuplet 3:0 (note c4 :8)))").is_err());
    assert!(lang::compile_measure_str("(measure (tuplet 3:2 (rest :bad)))").is_err());
}

#[test]
fn test_pitch_full_forms_preserve_microtones_and_bounds() {
    use crate::lang::pitch::{compile_pitch, parse_pitch, parse_pitch_sexpr, parse_pitch_str};
    use crate::sexpr::Sexpr;
    use crate::{PitchAlter, PitchStep};
    let parse = |source: &str| crate::sexpr::parse(source).unwrap();
    for (step, expected) in [
        ("C", PitchStep::C),
        ("D", PitchStep::D),
        ("E", PitchStep::E),
        ("F", PitchStep::F),
        ("G", PitchStep::G),
        ("A", PitchStep::A),
        ("B", PitchStep::B),
    ] {
        let form = format!("(pitch :step {step} :octave 0)");
        let pitch = parse_pitch_sexpr(&parse(&form)).unwrap();
        assert_eq!(pitch.step, expected);
        assert_eq!(compile_pitch(&pitch).unwrap().octave, 0);
    }
    for (alter, expected) in [
        ("-2", PitchAlter::DoubleFlat),
        ("-1.5", PitchAlter::ThreeQuarterFlat),
        ("-1", PitchAlter::Flat),
        ("-0.5", PitchAlter::QuarterFlat),
        ("0", PitchAlter::Natural),
        ("0.5", PitchAlter::QuarterSharp),
        ("1", PitchAlter::Sharp),
        ("1.5", PitchAlter::ThreeQuarterSharp),
        ("2", PitchAlter::DoubleSharp),
    ] {
        let form = format!("(pitch :step F :alter {alter} :octave 9)");
        let pitch = parse_pitch_sexpr(&parse(&form)).unwrap();
        assert_eq!(pitch.alter, Some(expected));
        assert_eq!(
            compile_pitch(&pitch).unwrap().alter,
            Some(expected.to_semitones())
        );
    }
    for (suffix, alter) in [
        ("#", PitchAlter::Sharp),
        ("s", PitchAlter::Sharp),
        ("b", PitchAlter::Flat),
        ("##", PitchAlter::DoubleSharp),
        ("x", PitchAlter::DoubleSharp),
        ("bb", PitchAlter::DoubleFlat),
        ("n", PitchAlter::Natural),
        ("+", PitchAlter::QuarterSharp),
        ("d", PitchAlter::QuarterFlat),
        ("+#", PitchAlter::ThreeQuarterSharp),
        ("#+", PitchAlter::ThreeQuarterSharp),
        ("db", PitchAlter::ThreeQuarterFlat),
        ("bd", PitchAlter::ThreeQuarterFlat),
    ] {
        let name = format!("c{suffix}4");
        assert_eq!(parse_pitch_str(&name).unwrap().alter, Some(alter), "{name}");
        assert_eq!(
            parse_pitch(&name).unwrap().alter,
            Some(alter.to_semitones())
        );
    }
    assert!(parse_pitch_sexpr(&Sexpr::Integer(4)).is_err());
    for source in [
        "()",
        "(wrong)",
        "(pitch :step)",
        "(pitch :step CC :octave 4)",
        "(pitch :step 3 :octave 4)",
        "(pitch :step C)",
        "(pitch :octave 4)",
        "(pitch :step C :octave 10)",
        "(pitch :step C :octave -1)",
        "(pitch :step C :octave x)",
        "(pitch :step C :alter 3 :octave 4)",
        "(pitch :step C :alter 0.25 :octave 4)",
        "(pitch :step C :alter bogus :octave 4)",
        "(pitch :step C :unknown 2 :octave 4)",
        "(pitch C :octave 4)",
    ] {
        assert!(parse_pitch_sexpr(&parse(source)).is_err(), "{source}");
    }
    for name in ["", "c", "c#", "z4", "cé4", "c4x", "c10", "c999"] {
        assert!(parse_pitch_str(name).is_err(), "{name}");
    }
}

#[test]
fn test_duration_forms_numeric_types_and_invalid_bounds() {
    use crate::lang::ast::DurationBase;
    use crate::lang::duration::{
        compile_duration_type, parse_duration_sexpr, try_compile_duration_divisions_with,
    };
    for (number, base) in [
        (1, DurationBase::Whole),
        (2, DurationBase::Half),
        (4, DurationBase::Quarter),
        (8, DurationBase::Eighth),
        (16, DurationBase::Sixteenth),
        (32, DurationBase::ThirtySecond),
        (64, DurationBase::SixtyFourth),
        (128, DurationBase::OneTwentyEighth),
        (256, DurationBase::TwoFiftySixth),
        (512, DurationBase::FiveTwelfth),
        (1024, DurationBase::OneThousandTwentyFourth),
    ] {
        let form = format!("(duration :type {number} :dots 2)");
        let duration = parse_duration_sexpr(&crate::sexpr::parse(&form).unwrap()).unwrap();
        assert_eq!(duration.base, base);
        assert_eq!(duration.dots, 2);
        assert!(compile_duration_type(&base).size.is_none());
        assert!(try_compile_duration_divisions_with(&duration, 960).is_ok());
        assert!(try_compile_duration_divisions_with(&duration, 0).is_err());
    }
    for form in [
        ":q",
        "q.",
        "(duration :base quarter :dots 1)",
        "(duration :base :half :dots 4)",
    ] {
        assert!(
            parse_duration_sexpr(&crate::sexpr::parse(form).unwrap()).is_ok(),
            "{form}"
        );
    }
    for form in [
        "4",
        "()",
        "(wrong)",
        "(duration)",
        "(duration :base)",
        "(duration :base 3)",
        "(duration :base 4 :dots -1)",
        "(duration :base 4 :dots 5)",
        "(duration :base 4 :dots x)",
        "(duration :base 4 :unknown 1)",
        "(duration base 4)",
        "(duration :base (q))",
    ] {
        assert!(
            parse_duration_sexpr(&crate::sexpr::parse(form).unwrap()).is_err(),
            "{form}"
        );
    }
}

#[test]
fn test_instrument_shortcuts_and_part_metadata() {
    for (keyword, name) in [
        ("piano", "Piano"),
        ("violin", "Violin"),
        ("viola", "Viola"),
        ("violoncello", "Cello"),
        ("contrabass", "Double Bass"),
        ("flute", "Flute"),
        ("oboe", "Oboe"),
        ("clarinet", "Clarinet"),
        ("bassoon", "Bassoon"),
        ("french-horn", "Horn"),
        ("trumpet", "Trumpet"),
        ("trombone", "Trombone"),
        ("tuba", "Tuba"),
        ("vocal", "Voice"),
        ("soprano", "Soprano"),
        ("alto", "Alto"),
        ("tenor", "Tenor"),
        ("baritone", "Baritone"),
        ("guitar", "Guitar"),
        ("harp", "Harp"),
        ("timpani", "Timpani"),
        ("perc", "Percussion"),
        ("celesta", "Celesta"),
    ] {
        let source = format!("(part :{keyword} :id \"P7\" :abbr \"Inst.\" (measure (note c4 :q)))");
        let part = lang::compile_part_str(&source).unwrap();
        assert_eq!(part.score_part.part_name.value, name, "{keyword}");
        assert_eq!(part.part.id, "P7");
        assert_eq!(part.score_part.part_abbreviation.unwrap().value, "Inst.");
        assert_eq!(part.part.measures.len(), 1);
    }
    let part = lang::compile_part_str("(part)").unwrap();
    assert_eq!(part.score_part.part_name.value, "Part 1");
    let part = lang::compile_part_str("(part :name \"Solo\" :abbreviation \"S.\")").unwrap();
    assert_eq!(part.score_part.part_name.value, "Solo");
    assert_eq!(part.score_part.part_abbreviation.unwrap().value, "S.");
    for source in [
        "()",
        "(wrong)",
        "(part :name)",
        "(part :name 4)",
        "(part :id)",
        "(part :id 4)",
        "(part :abbr)",
        "(part :abbr 4)",
    ] {
        assert!(lang::compile_part_str(source).is_err(), "{source}");
    }
}

#[test]
fn test_dynamic_names_preserve_mark_identity_and_invalid_forms() {
    use crate::ir::direction::{DirectionTypeContent, DynamicElement};
    use crate::lang::ast::DynamicMark;
    use crate::lang::direction::{compile_dynamic, parse_dynamic_name};
    for (name, expected, element) in [
        ("pppppp", DynamicMark::PPPPPP, DynamicElement::PPPPPP),
        ("ppppp", DynamicMark::PPPPP, DynamicElement::PPPPP),
        ("pppp", DynamicMark::PPPP, DynamicElement::PPPP),
        ("ppp", DynamicMark::PPP, DynamicElement::PPP),
        ("mp", DynamicMark::MP, DynamicElement::MP),
        ("mf", DynamicMark::MF, DynamicElement::MF),
        ("fff", DynamicMark::FFF, DynamicElement::FFF),
        ("ffff", DynamicMark::FFFF, DynamicElement::FFFF),
        ("fffff", DynamicMark::FFFFF, DynamicElement::FFFFF),
        ("ffffff", DynamicMark::FFFFFF, DynamicElement::FFFFFF),
        ("sf", DynamicMark::SF, DynamicElement::SF),
        ("sfp", DynamicMark::SFP, DynamicElement::SFP),
        ("sfpp", DynamicMark::SFPP, DynamicElement::SFPP),
        ("sfz", DynamicMark::SFZ, DynamicElement::SFZ),
        ("sffz", DynamicMark::SFFZ, DynamicElement::SFFZ),
        ("sfzp", DynamicMark::SFZP, DynamicElement::SFZP),
        ("fz", DynamicMark::FZ, DynamicElement::FZ),
        ("pf", DynamicMark::PF, DynamicElement::PF),
        ("rf", DynamicMark::RF, DynamicElement::RF),
        ("rfz", DynamicMark::RFZ, DynamicElement::RFZ),
        ("niente", DynamicMark::N, DynamicElement::N),
        ("n", DynamicMark::N, DynamicElement::N),
        ("Niente", DynamicMark::N, DynamicElement::N),
    ] {
        assert_eq!(parse_dynamic_name(name).unwrap(), expected);
        let direction =
            compile_dynamic(&crate::sexpr::parse(&format!("({name})")).unwrap()).unwrap();
        assert!(
            matches!(&direction.direction_types[0].content, DirectionTypeContent::Dynamics(d) if d.content.as_slice() == [element]),
            "{name}"
        );
    }
    for source in ["()", "4", "(4)", "(unknown)"] {
        assert!(
            compile_dynamic(&crate::sexpr::parse(source).unwrap()).is_err(),
            "{source}"
        );
    }
}

#[test]
fn test_tempo_notation_all_base_values_preserve_unit() {
    use crate::ir::direction::{DirectionTypeContent, MetronomeContent};
    use crate::ir::duration::NoteTypeValue;
    use crate::lang::ast::{DurationBase, TempoMark};
    use crate::lang::direction::compile_tempo_mark;
    for (base, expected) in [
        (DurationBase::Maxima, NoteTypeValue::Maxima),
        (DurationBase::Long, NoteTypeValue::Long),
        (DurationBase::Breve, NoteTypeValue::Breve),
        (DurationBase::Whole, NoteTypeValue::Whole),
        (DurationBase::Half, NoteTypeValue::Half),
        (DurationBase::Quarter, NoteTypeValue::Quarter),
        (DurationBase::Eighth, NoteTypeValue::Eighth),
        (DurationBase::Sixteenth, NoteTypeValue::N16th),
        (DurationBase::ThirtySecond, NoteTypeValue::N32nd),
        (DurationBase::SixtyFourth, NoteTypeValue::N64th),
        (DurationBase::OneTwentyEighth, NoteTypeValue::N128th),
        (DurationBase::TwoFiftySixth, NoteTypeValue::N256th),
        (DurationBase::FiveTwelfth, NoteTypeValue::N512th),
        (
            DurationBase::OneThousandTwentyFourth,
            NoteTypeValue::N1024th,
        ),
    ] {
        let mark = TempoMark {
            text: None,
            beat_unit: Some(base),
            beat_unit_dots: 2,
            per_minute: Some(72),
        };
        let direction = compile_tempo_mark(&mark).unwrap();
        match &direction.direction_types[0].content {
            DirectionTypeContent::Metronome(m) => match &m.content {
                MetronomeContent::PerMinute {
                    beat_unit,
                    beat_unit_dots,
                    per_minute,
                } => {
                    assert_eq!(*beat_unit, expected);
                    assert_eq!(*beat_unit_dots, 2);
                    assert_eq!(per_minute.value, "72");
                }
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }
}
