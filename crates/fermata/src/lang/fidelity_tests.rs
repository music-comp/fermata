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
