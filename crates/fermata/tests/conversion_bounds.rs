use fermata::ir::duration::{DurationError, NoteTypeValue, TimeModification, try_scale_duration};
use fermata::musicxml::{self, try_calculate_duration, try_note_type_to_divisions};
use fermata::sexpr::{FromSexpr, ToSexpr, parse, parse_all, print_sexpr};

fn score(body: &str) -> String {
    format!(
        r#"<score-partwise version="4.0"><work><work-title>A &amp; B &lt; C &#65; é</work-title></work><part-list><score-part id="P&amp;lt;"><part-name>P &amp; Q</part-name></score-part></part-list><part id="P&amp;lt;"><measure number="1">{body}</measure></part></score-partwise>"#
    )
}

#[test]
fn test_xml_parse_entities_preserves_text_and_identity() {
    let parsed = musicxml::parse(&score("")).unwrap();
    assert_eq!(
        parsed.work.as_ref().unwrap().work_title.as_deref(),
        Some("A & B < C A é")
    );
    assert_eq!(parsed.parts[0].id, "P&lt;");
    assert_eq!(
        musicxml::parse(&musicxml::emit(&parsed).unwrap()).unwrap(),
        parsed
    );
}

#[test]
fn test_xml_parse_document_tail_requires_eof() {
    let input = score("");
    assert!(musicxml::parse(&format!("{input} \n<!-- tail --><?ok yes?>")).is_ok());
    for tail in ["garbage", "<score-partwise/>"] {
        assert!(musicxml::parse(&format!("{input}{tail}")).is_err());
    }
}

#[test]
fn test_xml_parse_note_requires_content_and_duration() {
    for note in [
        "<note/>",
        "<note></note>",
        "<note><rest/></note>",
        "<note><rest/><duration>0</duration></note>",
        "<note><rest/><duration>-1</duration></note>",
        "<note><rest/><pitch><step>C</step><octave>4</octave></pitch><duration>1</duration></note>",
    ] {
        assert!(musicxml::parse(&score(note)).is_err(), "{note}");
    }
    assert!(
        musicxml::parse(&score(
            "<note><grace/><pitch><step>C</step><octave>4</octave></pitch></note>"
        ))
        .is_ok()
    );
    assert!(
        musicxml::parse(&score(
            "<note><rest/><duration>1</duration><extension>ignored</extension></note>"
        ))
        .is_ok()
    );
}

#[test]
fn test_primitive_sexpr_roundtrip_preserves_boundaries() {
    assert!(!bool::from_sexpr(&parse(&print_sexpr(&false.to_sexpr())).unwrap()).unwrap());
    assert_eq!(42u64.to_sexpr(), fermata::sexpr::Sexpr::Integer(42));
    for n in [u64::MAX, i64::MAX as u64 + 1] {
        assert_eq!(
            u64::from_sexpr(&parse(&print_sexpr(&n.to_sexpr())).unwrap()).unwrap(),
            n
        );
    }
    assert_eq!(
        usize::from_sexpr(&parse(&print_sexpr(&usize::MAX.to_sexpr())).unwrap()).unwrap(),
        usize::MAX
    );
    for text in [
        "(unsigned \"-1\")",
        "(wrong \"12\")",
        "(unsigned \"18446744073709551616\")",
        "\"12\"",
    ] {
        assert!(u64::from_sexpr(&parse(text).unwrap()).is_err(), "{text}");
    }
    for value in [0.5f64, 1e20, -1e20, -0.0] {
        let text = print_sexpr(&value.to_sexpr());
        let restored = f64::from_sexpr(&parse(&text).unwrap()).unwrap();
        assert_eq!(restored.to_bits(), value.to_bits(), "{text}");
    }
    assert_eq!(
        parse("#true").unwrap(),
        fermata::sexpr::Sexpr::symbol("#true")
    );
    assert!(parse_all(&format!("{}é", "a".repeat(19))).is_ok());
    assert!(parse(&format!("(a) {}é", "a".repeat(19))).is_err());
}

#[test]
fn test_duration_checked_adapters_round_once_and_reject_invalid() {
    assert_eq!(
        try_note_type_to_divisions(&NoteTypeValue::N512th, 960),
        Ok(8)
    );
    assert_eq!(
        try_note_type_to_divisions(&NoteTypeValue::N1024th, 960),
        Ok(4)
    );
    let triplet = TimeModification {
        actual_notes: 3,
        normal_notes: 2,
        normal_type: None,
        normal_dots: 0,
    };
    assert_eq!(
        try_calculate_duration(&NoteTypeValue::Quarter, 0, Some(&triplet), 960),
        Ok(640)
    );
    assert_eq!(try_scale_duration(u64::MAX, 2, 2), Ok(u64::MAX));
    assert!(matches!(
        try_scale_duration(1, 1, 0),
        Err(DurationError::InvalidRatio)
    ));
    assert!(try_calculate_duration(&NoteTypeValue::Maxima, 0, None, u32::MAX).is_err());
    assert!(try_note_type_to_divisions(&NoteTypeValue::Quarter, 0).is_err());
}

#[test]
fn test_parse_spanned_preserves_utf8_byte_ranges() {
    let source = " ; comment\n(é (note :pitch C4))";
    let tree = fermata::sexpr::parser::parse_spanned(source).unwrap();
    assert_eq!(&source[tree.span], "(é (note :pitch C4))");
    assert_eq!(&source[tree.children[0].span.clone()], "é");
    assert_eq!(&source[tree.children[1].children[0].span.clone()], "note");
}
