use crate::ir::duration::{DurationError, NoteTypeValue, TimeModification};
use crate::musicxml::{
    self, try_apply_dots, try_apply_time_modification, try_calculate_duration,
    try_note_type_to_divisions,
};

fn document(body: &str) -> String {
    format!(
        r#"<score-partwise version="4.0"><part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list><part id="P1"><measure number="1">{body}</measure></part></score-partwise>"#
    )
}

#[test]
fn test_parse_score_rejects_invalid_note_domains() {
    for body in [
        "<note/>",
        "<note></note>",
        "<note><pitch><step>C</step><octave>4</octave></pitch></note>",
        "<note><rest/><duration>0</duration></note>",
        "<note><rest/><duration>-2</duration></note>",
        "<note><rest/><duration>0.5</duration></note>",
        "<note><rest/><duration>18446744073709551616</duration></note>",
        "<note><rest/><unpitched/><duration>1</duration></note>",
        "<note><grace/><rest/><duration>1</duration></note>",
        "<note><grace/><cue/><rest/></note>",
        "<note pizzicato=\"maybe\"><rest/><duration>1</duration></note>",
        "<note default-x=\"bad\"><rest/><duration>1</duration></note>",
        "<note><rest/><duration>1</duration><instrument/></note>",
        "<note><rest/><duration>1</duration><type size=\"tiny\">quarter</type></note>",
        "<note><rest/><duration>1</duration><type>unrecognized</type></note>",
        "<note><rest/><duration>1</duration><dot placement=\"sideways\"/></note>",
        "<note><pitch><step>H</step><octave>4</octave></pitch><duration>1</duration></note>",
        "<note><pitch><step>C</step></pitch><duration>1</duration></note>",
        "<note><pitch><octave>4</octave></pitch><duration>1</duration></note>",
    ] {
        assert!(musicxml::parse(&document(body)).is_err(), "{body}");
    }
}

#[test]
fn test_parse_score_rejects_invalid_attribute_structures() {
    for body in [
        "<attributes><part-symbol>bad</part-symbol></attributes>",
        "<attributes><part-symbol top-staff=\"x\">brace</part-symbol></attributes>",
        "<attributes><staff-details staff-type=\"unknown\"/></attributes>",
        "<attributes><staff-details><staff-lines>bad</staff-lines></staff-details></attributes>",
        "<attributes><staff-details><staff-tuning/></staff-details></attributes>",
        "<attributes><measure-style></measure-style></attributes>",
        "<attributes><measure-style><multiple-rest>bad</multiple-rest></measure-style></attributes>",
        "<attributes><measure-style><measure-repeat type=\"bad\"/></measure-style></attributes>",
        "<attributes><measure-style><slash type=\"start\" use-stems=\"maybe\"/></measure-style></attributes>",
        "<attributes><measure-style><multiple-rest>2</multiple-rest><slash type=\"start\"/></measure-style></attributes>",
        "<direction><direction-type><bracket type=\"start\" line-end=\"bad\"/></direction-type></direction>",
    ] {
        assert!(musicxml::parse(&document(body)).is_err(), "{body}");
    }
}

#[test]
fn test_parse_score_rejects_invalid_xml_tail_and_entities() {
    let xml = document("");
    for suffix in ["x", "<another/>", "<?unterminated", "<!--unterminated"] {
        assert!(
            musicxml::parse(&format!("{xml}{suffix}")).is_err(),
            "{suffix}"
        );
    }
    assert!(musicxml::parse(&xml.replace("Piano", "&unknown;")).is_err());
    assert!(musicxml::parse(&xml.replace("Piano", "&#x110000;")).is_err());
    assert!(musicxml::parse(&xml.replace("Piano", "&#0;")).is_err());
    assert!(musicxml::parse(&xml.replace("Piano", "&amp;lt;")).is_ok());
    assert!(musicxml::parse("<score-partwise><part-list>").is_err());
    assert!(musicxml::parse("<score-timewise/>").is_err());
    assert!(musicxml::parse("").is_err());
}

#[test]
fn test_duration_checked_adapters_reject_invalid_domains() {
    let invalid = TimeModification {
        actual_notes: 0,
        normal_notes: 2,
        normal_type: None,
        normal_dots: 0,
    };
    assert_eq!(
        try_apply_time_modification(960, &invalid),
        Err(DurationError::InvalidRatio)
    );
    let invalid = TimeModification {
        actual_notes: 3,
        normal_notes: 0,
        normal_type: None,
        normal_dots: 0,
    };
    assert_eq!(
        try_calculate_duration(&NoteTypeValue::Quarter, 0, Some(&invalid), 960),
        Err(DurationError::InvalidRatio)
    );
    assert_eq!(
        try_note_type_to_divisions(&NoteTypeValue::Quarter, 0),
        Err(DurationError::InvalidDivisions)
    );
    assert_eq!(
        try_apply_dots(u32::MAX, 1),
        Err(DurationError::ArithmeticOverflow)
    );
    assert_eq!(
        try_note_type_to_divisions(&NoteTypeValue::Maxima, u32::MAX),
        Err(DurationError::ArithmeticOverflow)
    );
    assert_eq!(try_apply_dots(1, 1), Ok(2));
    assert_eq!(
        try_calculate_duration(&NoteTypeValue::Eighth, 1, None, 960),
        Ok(720)
    );
}

#[test]
fn test_parse_score_preserves_other_notation_and_empty_heel_toe() {
    use crate::ir::common::{AboveBelow, StartStopSingle, YesNo};
    use crate::ir::measure::MusicDataElement;
    use crate::ir::notation::{NotationContent, TechnicalElement};
    let body = r#"<note><rest/><duration>1</duration><notations><other-notation type="single" number="2" print-object="no" placement="above" default-x="3">Echo &amp; more</other-notation><technical><heel substitution="yes" placement="below"/><toe substitution="no" placement="above"/></technical></notations></note>"#;
    let score = musicxml::parse(&document(body)).unwrap();
    let MusicDataElement::Note(note) = &score.parts[0].measures[0].content[0] else {
        panic!("expected note")
    };
    let content = &note.notations[0].content;
    let NotationContent::OtherNotation(other) = &content[0] else {
        panic!("expected other notation")
    };
    assert_eq!(other.value, "Echo & more");
    assert_eq!(other.r#type, StartStopSingle::Single);
    assert_eq!(other.number, Some(2));
    assert_eq!(other.print_object, Some(YesNo::No));
    assert_eq!(other.placement, Some(AboveBelow::Above));
    assert_eq!(other.print_style.position.default_x, Some(3.0));
    let NotationContent::Technical(technical) = &content[1] else {
        panic!("expected technical")
    };
    let TechnicalElement::Heel(heel) = &technical.content[0] else {
        panic!("expected heel")
    };
    let TechnicalElement::Toe(toe) = &technical.content[1] else {
        panic!("expected toe")
    };
    assert_eq!(heel.substitution, Some(YesNo::Yes));
    assert_eq!(heel.placement, Some(AboveBelow::Below));
    assert_eq!(toe.substitution, Some(YesNo::No));
    assert_eq!(toe.placement, Some(AboveBelow::Above));
    assert_eq!(
        musicxml::parse(&musicxml::emit(&score).unwrap()).unwrap(),
        score
    );
}

#[test]
fn test_parse_emit_attributes_preserves_schema_fields() {
    use crate::ir::attributes::{MeasureStyleContent, StaffType};
    use crate::ir::common::StartStop;
    use crate::ir::measure::MusicDataElement;
    let body = r#"<attributes><staff-details><staff-type>cue</staff-type><staff-lines>4</staff-lines><staff-tuning line="2"><tuning-step>G</tuning-step><tuning-alter>-0.5</tuning-alter><tuning-octave>3</tuning-octave></staff-tuning></staff-details><measure-style><measure-repeat type="start" slashes="3"/></measure-style><measure-style><beat-repeat type="start" slashes="3"/></measure-style></attributes>"#;
    let score = musicxml::parse(&document(body)).unwrap();
    let MusicDataElement::Attributes(attrs) = &score.parts[0].measures[0].content[0] else {
        panic!("expected attributes")
    };
    assert_eq!(attrs.staff_details[0].staff_type, Some(StaffType::Cue));
    assert_eq!(attrs.staff_details[0].staff_lines, Some(4));
    assert_eq!(attrs.staff_details[0].staff_tuning[0].line, 2);
    assert_eq!(
        attrs.staff_details[0].staff_tuning[0].tuning_alter,
        Some(-0.5)
    );
    assert!(matches!(
        attrs.measure_styles[0].content,
        MeasureStyleContent::MeasureRepeat {
            r#type: StartStop::Start,
            slashes: Some(3)
        }
    ));
    assert!(matches!(
        attrs.measure_styles[1].content,
        MeasureStyleContent::BeatRepeat {
            r#type: StartStop::Start,
            slashes: Some(3)
        }
    ));
    let xml = musicxml::emit(&score).unwrap();
    assert!(xml.contains("<staff-type>cue</staff-type>"));
    assert!(xml.contains("<measure-repeat type=\"start\" slashes=\"3\""));
    assert!(xml.contains("<beat-repeat type=\"start\" slashes=\"3\""));
    assert_eq!(musicxml::parse(&xml).unwrap(), score);
    for repeat in [
        r#"<measure-repeat type="start" slashes="3">2</measure-repeat>"#,
        r#"<beat-repeat type="start" slashes="3">2</beat-repeat>"#,
        r#"<measure-repeat type="start" slashes="bad"/>"#,
        r#"<beat-repeat type="start" slashes="bad"/>"#,
    ] {
        let xml = document(&format!(
            "<attributes><measure-style>{repeat}</measure-style></attributes>"
        ));
        assert!(musicxml::parse(&xml).is_err(), "{repeat}");
    }
    let paired = r#"<attributes><measure-style><measure-repeat type="stop" slashes="2"></measure-repeat></measure-style><measure-style><beat-repeat type="stop" slashes="2"></beat-repeat></measure-style></attributes>"#;
    let score = musicxml::parse(&document(paired)).unwrap();
    let xml = musicxml::emit(&score).unwrap();
    assert!(xml.contains("slashes=\"2\""));
    assert_eq!(musicxml::parse(&xml).unwrap(), score);
}

#[test]
fn test_parse_emit_editorial_preserves_text_and_attributes() {
    use crate::ir::common::YesNo;
    use crate::ir::measure::MusicDataElement;
    let body = r#"<attributes><footnote xml:lang="en" default-x="2">A &amp; B</footnote><level reference="yes">reference</level><divisions>960</divisions></attributes><note><rest/><duration>1</duration><notations><footnote>note text</footnote><level reference="no">detail</level></notations></note>"#;
    let score = musicxml::parse(&document(body)).unwrap();
    let MusicDataElement::Attributes(attrs) = &score.parts[0].measures[0].content[0] else {
        panic!("expected attributes")
    };
    let footnote = attrs.editorial.footnote.as_ref().unwrap();
    assert_eq!(footnote.value, "A & B");
    assert_eq!(footnote.lang.as_deref(), Some("en"));
    assert_eq!(footnote.print_style.position.default_x, Some(2.0));
    assert_eq!(
        attrs.editorial.level.as_ref().unwrap().reference,
        Some(YesNo::Yes)
    );
    let MusicDataElement::Note(note) = &score.parts[0].measures[0].content[1] else {
        panic!("expected note")
    };
    assert_eq!(
        note.notations[0].editorial.footnote.as_ref().unwrap().value,
        "note text"
    );
    assert_eq!(
        note.notations[0]
            .editorial
            .level
            .as_ref()
            .unwrap()
            .reference,
        Some(YesNo::No)
    );
    let xml = musicxml::emit(&score).unwrap();
    assert!(xml.contains("A &amp; B"));
    assert!(xml.contains("reference=\"yes\""));
    assert_eq!(musicxml::parse(&xml).unwrap(), score);
    assert!(
        musicxml::parse(&document(
            "<attributes/><note><rest/><duration>1</duration><notations/></note>"
        ))
        .is_ok()
    );
}

#[test]
fn test_parse_score_rejects_missing_and_zero_ratios() {
    for body in [
        "<attributes><divisions>0</divisions></attributes>",
        "<attributes><divisions/></attributes>",
        "<note><rest/><duration>1</duration><time-modification/></note>",
        "<note><rest/><duration>1</duration><pitch/></note>",
        "<note><grace/><rest/><duration/></note>",
        "<attributes><divisions>-1</divisions></attributes>",
        "<note><rest/><duration>1</duration><time-modification><actual-notes>0</actual-notes><normal-notes>2</normal-notes></time-modification></note>",
        "<note><rest/><duration>1</duration><time-modification><actual-notes>3</actual-notes><normal-notes>0</normal-notes></time-modification></note>",
        "<note><rest/><duration>1</duration><time-modification><actual-notes>3</actual-notes></time-modification></note>",
        "<note><rest/><duration>1</duration><time-modification><normal-notes>2</normal-notes></time-modification></note>",
    ] {
        assert!(musicxml::parse(&document(body)).is_err(), "{body}");
    }
    let valid = "<note><rest/><duration>640</duration><time-modification><actual-notes>3</actual-notes><normal-notes>2</normal-notes></time-modification></note>";
    let score = musicxml::parse(&document(valid)).unwrap();
    let xml = musicxml::emit(&score).unwrap();
    assert!(xml.contains("<duration>640</duration>"));
    assert_eq!(musicxml::parse(&xml).unwrap(), score);
}

#[test]
fn test_emit_attributes_uses_ir_staff_and_repeat_fields() {
    use crate::ir::attributes::{MeasureStyleContent, StaffType};
    use crate::ir::measure::MusicDataElement;
    let body = r#"<attributes><staff-details><staff-type>cue</staff-type><staff-lines>4</staff-lines></staff-details><measure-style><measure-repeat type="start" slashes="3"/></measure-style><measure-style><beat-repeat type="stop" slashes="2"/></measure-style></attributes>"#;
    let mut score = musicxml::parse(&document(body)).unwrap();
    let MusicDataElement::Attributes(attrs) = &mut score.parts[0].measures[0].content[0] else {
        panic!("expected attributes")
    };
    attrs.staff_details[0].staff_type = Some(StaffType::Regular);
    let MeasureStyleContent::MeasureRepeat { slashes, .. } = &mut attrs.measure_styles[0].content
    else {
        panic!("expected measure repeat")
    };
    *slashes = Some(5);
    let MeasureStyleContent::BeatRepeat { slashes, .. } = &mut attrs.measure_styles[1].content
    else {
        panic!("expected beat repeat")
    };
    *slashes = Some(4);
    let xml = musicxml::emit(&score).unwrap();
    assert!(xml.contains("<staff-type>regular</staff-type>"));
    assert!(xml.contains("<measure-repeat type=\"start\" slashes=\"5\""));
    assert!(xml.contains("<beat-repeat type=\"stop\" slashes=\"4\""));
}

#[test]
fn test_parse_score_invalid_fields_report_source_positions() {
    for body in [
        "<attributes><divisions>0</divisions></attributes>",
        "<attributes><measure-style><measure-repeat type=\"start\" slashes=\"3\">2</measure-repeat></measure-style></attributes>",
        "<attributes><staff-details><staff-type>wrong</staff-type></staff-details></attributes>",
        "<note><rest/><duration>1</duration><time-modification><actual-notes>0</actual-notes><normal-notes>2</normal-notes></time-modification></note>",
    ] {
        let input = document(body);
        let error = musicxml::parse(&input).unwrap_err();
        let position = error.position().expect("source position");
        assert!(position > 0 && position <= input.len(), "{error:?}");
        assert!(position >= input.find(body).unwrap(), "{error:?}");
    }
}
