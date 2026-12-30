//! Public key policy and compatibility across compiler entry points.
use fermata::ir::attributes::{Attributes, ClefSign, KeyContent, Mode, TimeContent};
use fermata::ir::measure::MusicDataElement;
use fermata::{
    CompileOptions, KeyPolicy, Target, compile, compile_to, compile_with_key_policy, lang, parse,
};

fn attributes(
    score: &fermata::ir::ScorePartwise,
    part: usize,
    measure: usize,
) -> Option<&Attributes> {
    score.parts[part].measures[measure]
        .content
        .iter()
        .find_map(|item| match item {
            MusicDataElement::Attributes(attrs) => Some(attrs.as_ref()),
            _ => None,
        })
}

fn keys(attrs: &Attributes) -> Vec<(i8, Option<Mode>)> {
    attrs
        .keys
        .iter()
        .map(|key| match &key.content {
            KeyContent::Traditional(key) => {
                assert!(key.cancel.is_none());
                (key.fifths, key.mode)
            }
            KeyContent::NonTraditional(_) => panic!("unexpected nontraditional key"),
        })
        .collect()
}

#[test]
fn test_compile_with_key_policy_default_preserves_legacy_targets() {
    let source = "(score (part :piano (measure (note c4 :q))))";
    let score = parse(source).unwrap();
    assert_eq!(KeyPolicy::default(), KeyPolicy::DefaultToCMajor);
    for target in [Target::MusicXml, Target::Sexpr] {
        let old = compile(&score, CompileOptions { target }).unwrap();
        assert_eq!(old, compile_to(&score, target).unwrap());
        assert_eq!(
            old,
            compile_with_key_policy(
                &score,
                CompileOptions { target },
                KeyPolicy::DefaultToCMajor
            )
            .unwrap()
        );
        assert_ne!(
            old,
            compile_with_key_policy(&score, CompileOptions { target }, KeyPolicy::ExplicitOnly)
                .unwrap()
        );
    }
    assert_eq!(
        lang::compile(source).unwrap(),
        lang::compile_with_key_policy(source, KeyPolicy::DefaultToCMajor).unwrap()
    );
    assert_eq!(
        lang::compile_str(source).unwrap(),
        lang::compile(source).unwrap()
    );
}

#[test]
fn test_compile_with_key_policy_missing_keys_preserve_other_defaults() {
    for (opening, beats, clef) in [
        ("", "4", ClefSign::G),
        ("(time 3 4) (clef :bass)", "3", ClefSign::F),
    ] {
        let source = format!("(score (part :piano (measure {opening} (note c4 :q))))");
        let ir = lang::compile_with_key_policy(&source, KeyPolicy::ExplicitOnly).unwrap();
        let attrs = attributes(&ir, 0, 0).unwrap();
        assert_eq!(attrs.divisions, Some(960));
        assert!(attrs.keys.is_empty());
        assert_eq!(attrs.clefs[0].sign, clef);
        let TimeContent::Measured { signatures } = &attrs.times[0].content else {
            panic!("expected measured time")
        };
        assert_eq!(signatures[0].beats, beats);
        assert_eq!(signatures[0].beat_type, "4");
        let legacy = lang::compile(&source).unwrap();
        assert_eq!(
            keys(attributes(&legacy, 0, 0).unwrap()),
            [(0, Some(Mode::Major))]
        );
        let score = parse(&source).unwrap();
        for options in [CompileOptions::musicxml(), CompileOptions::sexpr()] {
            let output =
                compile_with_key_policy(&score, options.clone(), KeyPolicy::ExplicitOnly).unwrap();
            if options.target == Target::MusicXml {
                assert!(!output.contains("<key"));
            } else {
                use fermata::sexpr::{ToSexpr, print_sexpr};
                assert_eq!(output, print_sexpr(&ir.to_sexpr()));
            }
        }
    }
}

#[test]
fn test_compile_with_key_policy_explicit_changes_preserve_part_order() {
    let source = "(score
        (part :piano (measure (key c :major) (note c4 :q))
          (measure (key g :major) (note g4 :q)) (measure (note a4 :q)))
        (part :cello (measure (key a :minor) (note a3 :q))
          (measure (note b3 :q)))
        (part :violin (measure (note c5 :q)) (measure (key g :major) (note g5 :q))))";
    let ir = lang::compile_with_key_policy(source, KeyPolicy::ExplicitOnly).unwrap();
    assert_eq!(
        keys(attributes(&ir, 0, 0).unwrap()),
        [(0, Some(Mode::Major))]
    );
    assert_eq!(
        keys(attributes(&ir, 0, 1).unwrap()),
        [(1, Some(Mode::Major))]
    );
    assert!(attributes(&ir, 0, 2).is_none());
    assert_eq!(
        keys(attributes(&ir, 1, 0).unwrap()),
        [(0, Some(Mode::Minor))]
    );
    assert!(attributes(&ir, 1, 1).is_none());
    assert!(attributes(&ir, 2, 0).unwrap().keys.is_empty());
    assert_eq!(
        keys(attributes(&ir, 2, 1).unwrap()),
        [(1, Some(Mode::Major))]
    );
    for source in ["(score)", "(score (part :piano))"] {
        assert!(lang::compile_with_key_policy(source, KeyPolicy::ExplicitOnly).is_ok());
    }
}

#[test]
fn test_compile_with_key_policy_invalid_source_preserves_diagnostics() {
    for source in [
        "(score (",
        "(score (part :piano (measure (note invalid :q))))",
        "(score (part :piano (measure (note c4 :invalid))))",
        "(score (part :piano (measure (note c4 :q :staff 0))))",
        "(score (part :piano (measure (tuplet 0:2 (note c4 :8)))))",
    ] {
        let old = lang::compile(source).unwrap_err();
        for policy in [KeyPolicy::DefaultToCMajor, KeyPolicy::ExplicitOnly] {
            let error = lang::compile_with_key_policy(source, policy).unwrap_err();
            assert_eq!(format!("{old:?}"), format!("{error:?}"), "{source}");
            assert_eq!(old.to_string(), error.to_string(), "{source}");
        }
    }
}

#[test]
fn test_compile_with_key_policy_mid_measure_key_remains_in_place() {
    let source = "(score (part :piano (measure (note d4 :h) (key g :major) (note d4 :h))))";
    let ir = lang::compile_with_key_policy(source, KeyPolicy::ExplicitOnly).unwrap();
    let content = &ir.parts[0].measures[0].content;
    assert!(matches!(&content[0], MusicDataElement::Attributes(attrs) if attrs.keys.is_empty()));
    assert!(matches!(&content[1], MusicDataElement::Note(_)));
    let MusicDataElement::Attributes(attrs) = &content[2] else {
        panic!("expected key change")
    };
    assert_eq!(keys(attrs), [(1, Some(Mode::Major))]);
    assert!(matches!(&content[3], MusicDataElement::Note(_)));
}
