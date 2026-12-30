//! Fermata -> IR compiler.
//!
//! This module orchestrates the compilation of Fermata syntax to Music IR.

use crate::ir::score::ScorePartwise;
use crate::sexpr::Sexpr;
use crate::sexpr::parser::{SpannedSexpr, parse_spanned};

use super::ast::FermataScore;
use super::error::{CompileError, CompileResult};

/// Compile Fermata source text to Music IR.
///
/// # Example
///
/// ```rust,ignore
/// use fermata::lang::compile;
///
/// let source = r#"
///     (score :title "Test"
///       (part :piano
///         (measure
///           (note c4 :q))))
/// "#;
/// let score = compile(source)?;
/// ```
pub fn compile(source: &str) -> CompileResult<ScorePartwise> {
    compile_with_key_policy(source, crate::KeyPolicy::default())
}

/// Compile source to Music IR using the chosen opening key policy.
///
/// # Errors
///
/// Returns a source-aware error if parsing or validation fails.
pub fn compile_with_key_policy(
    source: &str,
    policy: crate::KeyPolicy,
) -> CompileResult<ScorePartwise> {
    with_source(source, true, |sexpr, context| {
        let ast = super::score::parse_score_with_context(sexpr, Some(context))?;
        super::score::compile_with_key_policy(&ast, policy)
    })
}

/// Compile a single note (for testing/incremental development)
pub fn compile_note_str(source: &str) -> CompileResult<crate::ir::note::Note> {
    with_source(source, true, |sexpr, _| super::note::compile_note(sexpr))
}

/// Compile a single pitch (for testing)
pub fn compile_pitch_str(source: &str) -> CompileResult<crate::ir::pitch::Pitch> {
    with_source(source, true, |sexpr, _| match sexpr {
        Sexpr::Symbol(s) => super::pitch::parse_pitch(s),
        _ => Err(CompileError::type_mismatch(
            "pitch symbol",
            format!("{sexpr:?}"),
        )),
    })
}

/// Compile a single measure (for testing/incremental development)
pub fn compile_measure_str(source: &str) -> CompileResult<crate::ir::measure::Measure> {
    with_source(source, true, |sexpr, context| {
        let measure = super::measure::parse_measure_with_context(sexpr, 1, Some(context))?;
        super::measure::compile_fermata_measure(&measure)
    })
}

/// Compile a single part (for testing/incremental development)
pub fn compile_part_str(source: &str) -> CompileResult<super::part::CompiledPart> {
    with_source(source, true, |sexpr, context| {
        let part = super::part::parse_part_with_context(sexpr, 0, Some(context))?;
        super::part::compile_fermata_part(&part, 0)
    })
}

/// Check if a Fermata source is valid without fully compiling.
///
/// Returns Ok(()) if the source can be parsed and validated,
/// or an error describing what's wrong.
pub fn check(source: &str) -> CompileResult<()> {
    compile(source).map(|_| ())
}

/// Parse source into the language AST with source locations on errors.
pub fn parse(source: &str) -> CompileResult<FermataScore> {
    with_source(source, false, |sexpr, context| {
        super::score::parse_score_with_context(sexpr, Some(context))
    })
}

// Context follows only the children consumed by the score, part and measure
// interpreters. Ignored forms never participate in error attribution.
#[derive(Clone, Copy)]
pub(super) struct SourceContext<'a> {
    node: &'a SpannedSexpr,
    source: &'a str,
    pub(super) validate: bool,
}

impl<'a> SourceContext<'a> {
    pub(super) fn child(self, index: usize) -> Option<Self> {
        self.node
            .children
            .get(index)
            .map(|node| Self { node, ..self })
    }

    pub(super) fn wrap(self, error: CompileError) -> CompileError {
        if matches!(error, CompileError::WithSpan { .. }) {
            return error;
        }
        let mut range = self.node.span.clone();
        let head = self.node.children.first().and_then(|n| n.value.as_symbol());
        if matches!(head, Some("note" | "grace")) && matches!(error, CompileError::InvalidPitch(_))
        {
            if let Some(pitch) = self.node.children.get(1) {
                range = pitch.span.clone();
            }
        } else if head == Some("chord") && matches!(error, CompileError::InvalidPitch(_)) {
            if let Some(pitches) = self.node.children.get(1) {
                for pitch in &pitches.children {
                    if pitch
                        .value
                        .as_symbol()
                        .is_some_and(|s| super::pitch::parse_pitch_str(s).is_err())
                    {
                        range = pitch.span.clone();
                        break;
                    }
                }
            }
        } else if matches!(error, CompileError::InvalidDuration(_)) {
            // Inspect only the duration slot of the interpreted event.
            let index = match head {
                Some("rest") => Some(1),
                Some("note" | "chord") => Some(2),
                Some("grace") => {
                    let mut index = 2;
                    if self
                        .node
                        .children
                        .get(index)
                        .and_then(|n| n.value.as_keyword())
                        == Some("slash")
                    {
                        index += 1;
                    }
                    if self
                        .node
                        .children
                        .get(index)
                        .and_then(|n| n.value.as_keyword())
                        == Some("duration")
                    {
                        index += 1;
                    }
                    Some(index)
                }
                _ => None,
            };
            if let Some(arg) = index.and_then(|i| self.node.children.get(i)) {
                if let Some(text) = arg.value.as_keyword().or_else(|| arg.value.as_symbol()) {
                    if super::duration::parse_duration(text).is_err() {
                        range = arg.span.clone();
                    }
                }
            }
        } else if matches!(error, CompileError::InvalidNote(_)) {
            for pair in self.node.children.windows(2) {
                if matches!(pair[0].value.as_keyword(), Some("voice" | "staff")) {
                    let invalid = super::note::parse_u32(&pair[1].value)
                        .and_then(|value| {
                            if pair[0].value.as_keyword() == Some("staff") {
                                super::note::checked_staff(Some(value)).map(|_| ())
                            } else {
                                Ok(())
                            }
                        })
                        .is_err();
                    if invalid {
                        range = pair[1].span.clone();
                        break;
                    }
                }
            }
        }
        error.with_span(
            super::error::SourceSpan::new(range.start, range.end).with_source(self.source),
        )
    }
}

fn with_source<T>(
    source: &str,
    validate: bool,
    compile_form: impl FnOnce(&Sexpr, SourceContext<'_>) -> CompileResult<T>,
) -> CompileResult<T> {
    let tree = parse_spanned(source)?;
    let context = SourceContext {
        node: &tree,
        source,
        validate,
    };
    compile_form(&tree.value, context).map_err(|error| context.wrap(error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::measure::MusicDataElement;
    use crate::ir::note::{NoteContent, PitchRestUnpitched};
    use crate::ir::part::PartListElement;
    use crate::ir::pitch::Step;

    // === compile tests ===

    #[test]
    fn test_compile_empty_score() {
        let source = "(score)";
        let score = compile(source).unwrap();
        assert!(score.parts.is_empty());
    }

    #[test]
    fn test_compile_score_with_title() {
        let source = r#"(score :title "Test Score")"#;
        let score = compile(source).unwrap();
        assert!(score.work.is_some());
        assert_eq!(
            score.work.unwrap().work_title,
            Some("Test Score".to_string())
        );
    }

    #[test]
    fn test_compile_score_with_composer() {
        let source = r#"(score :composer "Test Composer")"#;
        let score = compile(source).unwrap();
        assert!(score.identification.is_some());
    }

    #[test]
    fn test_compile_score_with_part() {
        let source = r#"(score (part :name "Piano"))"#;
        let score = compile(source).unwrap();
        assert_eq!(score.parts.len(), 1);
        assert_eq!(score.parts[0].id, "P1");
    }

    #[test]
    fn test_compile_score_with_measure() {
        let source = r#"(score (part :piano (measure (note c4 :q))))"#;
        let score = compile(source).unwrap();
        assert_eq!(score.parts.len(), 1);
        assert_eq!(score.parts[0].measures.len(), 1);
    }

    #[test]
    fn test_compile_full_score() {
        let source = r#"
            (score
              :title "Simple Song"
              :composer "Test Composer"
              (part :piano
                (measure
                  (key c :major)
                  (time 4 4)
                  (clef :treble)
                  (note c4 :q)
                  (note d4 :q)
                  (note e4 :q)
                  (note f4 :q))
                (measure
                  (note g4 :h)
                  (note a4 :h))
                (measure
                  (note b4 :w)
                  (barline :final))))
        "#;
        let score = compile(source).unwrap();

        // Check metadata
        assert!(score.work.is_some());
        assert!(score.identification.is_some());

        // Check part
        assert_eq!(score.parts.len(), 1);
        assert_eq!(score.parts[0].measures.len(), 3);

        // Check part list
        assert_eq!(score.part_list.content.len(), 1);
        if let PartListElement::ScorePart(sp) = &score.part_list.content[0] {
            assert_eq!(sp.part_name.value, "Piano");
        }
    }

    #[test]
    fn test_compile_parse_error() {
        let source = "(score (";
        assert!(compile(source).is_err());
    }

    #[test]
    fn test_compile_invalid_form() {
        let source = "(invalid-form)";
        assert!(compile(source).is_err());
    }

    // === compile_note_str tests ===

    #[test]
    fn test_compile_note_str_simple() {
        let note = compile_note_str("(note c4 :q)").unwrap();
        if let NoteContent::Regular { full_note, .. } = &note.content {
            if let PitchRestUnpitched::Pitch(p) = &full_note.content {
                assert_eq!(p.step, Step::C);
                assert_eq!(p.octave, 4);
            } else {
                panic!("Expected Pitch");
            }
        } else {
            panic!("Expected Regular");
        }
    }

    #[test]
    fn test_compile_note_str_with_sharp() {
        let note = compile_note_str("(note f#4 :q)").unwrap();
        if let NoteContent::Regular { full_note, .. } = &note.content {
            if let PitchRestUnpitched::Pitch(p) = &full_note.content {
                assert_eq!(p.step, Step::F);
                assert_eq!(p.alter, Some(1.0));
            } else {
                panic!("Expected Pitch");
            }
        } else {
            panic!("Expected Regular");
        }
    }

    // === compile_pitch_str tests ===

    #[test]
    fn test_compile_pitch_str_simple() {
        let pitch = compile_pitch_str("c4").unwrap();
        assert_eq!(pitch.step, Step::C);
        assert_eq!(pitch.octave, 4);
    }

    #[test]
    fn test_compile_pitch_str_with_flat() {
        let pitch = compile_pitch_str("bb3").unwrap();
        assert_eq!(pitch.step, Step::B);
        assert_eq!(pitch.alter, Some(-1.0));
        assert_eq!(pitch.octave, 3);
    }

    #[test]
    fn test_compile_pitch_str_not_symbol() {
        assert!(compile_pitch_str("(c4)").is_err());
    }

    // === compile_measure_str tests ===

    #[test]
    fn test_compile_measure_str_simple() {
        let measure = compile_measure_str("(measure (note c4 :q))").unwrap();
        assert_eq!(measure.number, "1");
        assert_eq!(measure.content.len(), 1);
    }

    #[test]
    fn test_compile_measure_str_with_attributes() {
        let measure =
            compile_measure_str("(measure (key c :major) (time 4 4) (note c4 :q))").unwrap();

        // First element should be attributes
        assert!(matches!(
            measure.content[0],
            MusicDataElement::Attributes(_)
        ));
    }

    // === compile_part_str tests ===

    #[test]
    fn test_compile_part_str_simple() {
        let compiled = compile_part_str("(part :name \"Piano\")").unwrap();
        assert_eq!(compiled.part.id, "P1");
        assert_eq!(compiled.score_part.part_name.value, "Piano");
    }

    #[test]
    fn test_compile_part_str_with_measure() {
        let compiled = compile_part_str("(part :piano (measure (note c4 :q)))").unwrap();
        assert_eq!(compiled.part.measures.len(), 1);
    }

    // === check tests ===

    #[test]
    fn test_check_valid_score() {
        let source = "(score :title \"Test\" (part :piano))";
        assert!(check(source).is_ok());
    }

    #[test]
    fn test_check_invalid_syntax() {
        let source = "(score (";
        assert!(check(source).is_err());
    }

    #[test]
    fn test_check_invalid_form() {
        let source = "(invalid)";
        assert!(check(source).is_err());
    }

    // === Integration tests ===

    #[test]
    fn test_round_trip_simple_score() {
        let source = r#"(score :title "Test" (part :piano (measure (note c4 :q))))"#;
        let score = compile(source).unwrap();

        // Verify structure
        assert_eq!(score.parts.len(), 1);
        assert_eq!(score.parts[0].measures.len(), 1);
        assert!(!score.parts[0].measures[0].content.is_empty());
    }

    #[test]
    fn test_compile_multi_part_score() {
        let source = r#"
            (score
              :title "Duet"
              (part :violin
                (measure (note c5 :q)))
              (part :cello
                (measure (note c3 :q))))
        "#;
        let score = compile(source).unwrap();

        assert_eq!(score.parts.len(), 2);
        assert_eq!(score.parts[0].id, "P1");
        assert_eq!(score.parts[1].id, "P2");

        if let PartListElement::ScorePart(sp) = &score.part_list.content[0] {
            assert_eq!(sp.part_name.value, "Violin");
        }
        if let PartListElement::ScorePart(sp) = &score.part_list.content[1] {
            assert_eq!(sp.part_name.value, "Cello");
        }
    }

    #[test]
    fn test_compile_score_with_dynamics() {
        let source = r#"
            (score
              (part :piano
                (measure
                  (ff)
                  (note c4 :q))))
        "#;
        let score = compile(source).unwrap();

        // First measure should have: default attributes, direction (dynamics), and note
        let measure = &score.parts[0].measures[0];
        assert!(measure.content.len() >= 3);
        // Default attributes are auto-added at position 0
        assert!(matches!(
            measure.content[0],
            MusicDataElement::Attributes(_)
        ));
        // Direction is at position 1
        assert!(matches!(measure.content[1], MusicDataElement::Direction(_)));
    }

    #[test]
    fn test_compile_score_with_chord() {
        let source = r#"
            (score
              (part :piano
                (measure
                  (chord (c4 e4 g4) :q))))
        "#;
        let score = compile(source).unwrap();

        // Chord should expand to 3 notes, plus auto-added default attributes
        let measure = &score.parts[0].measures[0];
        assert_eq!(measure.content.len(), 4); // 1 attributes + 3 notes
        assert!(matches!(
            measure.content[0],
            MusicDataElement::Attributes(_)
        ));
    }
}
