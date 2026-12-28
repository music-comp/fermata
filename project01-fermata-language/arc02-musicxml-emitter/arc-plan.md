# MusicXML emitter

Produce ordered partwise MusicXML from typed scores in `src/musicxml/`, including divisions and notation.

Consumes Arc01 IR. Its output supplies Arc03 round-trip fixtures and the language pipeline.

## Historical sequence

| Slice | Input | Change or output |
|---|---|---|
| [slice01 · M1 · XML writer, divisions and score skeleton](slice01-writer-foundation/slice-plan.md) | IR | 1462693 |
| [slice02 · M2 · Attributes, notes and the Twinkle fixture](slice02-notes-attributes/slice-plan.md) | M1 | 620d702 |
| [slice03 · M3 · Voice movement, repeats and voltas](slice03-voices-barlines/slice-plan.md) | M1–2 | 620d702 |
| [slice04 · M4 · Dynamics, metronome, wedges and articulations](slice04-directions-notations/slice-plan.md) | Writer and note emission | 6ad82a1 |
| [slice05 · M5 · Lyrics, ornaments, technical marks and score header](slice05-extended-emission/slice-plan.md) | M1–4 | a77028f 6cb481b |

M2 and M3 share a diff. 9fc32bf split the emitter and 6cb481b added tests. The historical quick-xml version, module paths and external validation steps are preserved below. No MuseScore witness was recovered.

[Arc ledger](ledger.md) · [Diff and date index](../../artifacts/changes.md) · [Project roadmap](../project-plan.md)

## Version History

2026-12-28 · v1.0 · Part I reconstruction from the retained milestones and change history at `e369143`. No historical gate was adjudicated.


---

**Historical source** `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md` · original lines 1–60. Historical instructions and check marks carry no current authority.

# Fermata Phase 2: MusicXML Emitter — Implementation Plan

> **For:** Claude Code (Opus with Rust-SKILL.md agents)
> **Created:** 2026-01-31
> **Status:** Ready for execution

---

## Executive Summary

**Objective:** Implement `src/musicxml/emit.rs` that transforms the completed IR types into valid MusicXML 4.0 documents.

**Success Criteria:**

1. Generated MusicXML validates against the MusicXML 4.0 DTD
2. Output opens correctly in MuseScore 4
3. Round-trip fidelity: IR → XML → (future parser) → IR should be lossless
4. Clean, idiomatic Rust with comprehensive tests

**Estimated Scope:** ~20 implementation tasks, organized into 5 milestones

---

## Architecture Decision: XML Writer Strategy

### Recommended: `quick-xml` with Writer API

```toml
# Add to Cargo.toml
[dependencies]
quick-xml = "0.37"
```

**Rationale:**

- Well-maintained, fast, widely used
- `Writer` API provides streaming output (memory-efficient for large scores)
- Handles escaping, indentation, and encoding automatically
- Good error types for Result-based API

**Alternative considered:** Manual `fmt::Write` — more control but error-prone for complex documents.

---

## Module Structure

```
src/
├── ir/                    # ✅ Complete
│   └── (all existing modules)
├── musicxml/
│   ├── mod.rs             # Public API: emit(score) → Result<String>
│   ├── emit.rs            # Main emission logic
│   ├── writer.rs          # XmlWriter wrapper with helpers
│   └── divisions.rs       # Duration/divisions calculations
└── lib.rs                 # Re-export musicxml module
```

---



---

**Historical source** `crates/design/dev/0007-fermata-phase-2-musicxml-emitter-implementation-plan.md` · original lines 844–1041. Historical instructions and check marks carry no current authority.

## Testing Strategy

### Unit Tests

- Each `emit_*` function should have isolated unit tests
- Test both happy path and edge cases (empty collections, None values)
- Verify exact XML output using string comparison

### Integration Tests

- End-to-end tests from IR to complete MusicXML document
- Write output to `target/` for manual inspection
- Compare against known-good reference files where available

### Validation Tests

- Validate against MusicXML 4.0 DTD (can use `xmllint`)
- Open in MuseScore, verify no warnings
- Round-trip test preparation (emit → parse → compare IR)

### Example Validation Helper

```rust
// tests/helpers.rs
use std::process::Command;

pub fn validate_musicxml(xml: &str) -> bool {
    let temp_file = std::env::temp_dir().join("test.musicxml");
    std::fs::write(&temp_file, xml).unwrap();

    let output = Command::new("xmllint")
        .arg("--valid")
        .arg("--noout")
        .arg(&temp_file)
        .output();

    match output {
        Ok(o) => o.status.success(),
        Err(_) => {
            eprintln!("Warning: xmllint not found, skipping validation");
            true
        }
    }
}
```

---

## Implementation Notes for Claude Code

### Error Handling Pattern

Use `?` with map_err consistently:

```rust
// Standard pattern
w.text_element("foo", "bar").map_err(|e| EmitError::XmlWrite(e.to_string()))?;

// Consider a helper macro for cleaner code
macro_rules! xml_err {
    ($expr:expr) => {
        $expr.map_err(|e| EmitError::XmlWrite(e.to_string()))?
    };
}
```

### Element Ordering is Critical

MusicXML's XSD defines strict element order. When implementing `emit_note`, for example, elements MUST appear in this order:

1. grace/cue/chord+pitch/rest
2. duration (for non-grace)
3. tie
4. instrument
5. editorial-voice
6. type
7. dot
8. accidental
9. time-modification
10. stem
11. notehead
12. staff
13. beam
14. notations
15. lyric
16. play
17. listen

The MusicXML spec defines this precisely. Incorrect ordering will cause validation failures.

### Helpful XSD Reference Patterns

```rust
// For xs:choice - use enum in IR, match in emit
enum Content { A(TypeA), B(TypeB) }

// For xs:sequence with optional elements - emit in order, skip None
if let Some(x) = &data.field { emit_x(w, x)?; }

// For xs:attribute with default - emit only if different from default
if attr != default_value { elem = elem.attr("key", &attr); }

// For repeating elements (*)
for item in &data.items { emit_item(w, item)?; }
```

### Repository Coordination

The IR types are already implemented in `src/ir/`. You'll need to:

1. Ensure all enum variants have Display or helper functions for XML values
2. Add any missing type conversions (e.g., `Step` → "C", "D", etc.)
3. Coordinate with existing code style and patterns
4. Check how existing enums are named (some may need adjustment for MusicXML output)

---

## Checklist for Claude Code

### Before Starting

- [ ] Clone repository: `git clone ssh://git@codeberg.org/oxur/fermata.git`
- [ ] Run existing tests: `cargo test`
- [ ] Read through `src/ir/` to understand existing types
- [ ] Add `quick-xml = "0.37"` to Cargo.toml

### Milestone 1 Checklist

- [ ] Task 1.1: Create `src/musicxml/mod.rs`, `emit.rs`, `writer.rs`, `divisions.rs`
- [ ] Task 1.2: Implement `XmlWriter` helper with tests
- [ ] Task 1.3: Implement divisions calculator with tests
- [ ] Task 1.4: Implement score skeleton (part-list, parts, measures)

### Milestone 2 Checklist

- [ ] Task 2.1: Implement attributes (key, time, clef, divisions)
- [ ] Task 2.2: Implement core note (pitch, duration, type, dots)
- [ ] Task 2.3: Implement tie, grace, accidental, time-modification
- [ ] Task 2.4: Implement beam and notehead
- [ ] Task 2.5: Write "Twinkle Twinkle" integration test

### Milestone 3 Checklist

- [ ] Task 3.1: Implement backup/forward
- [ ] Task 3.2: Implement barline (style, repeat, ending)
- [ ] Task 3.3: Write multi-voice test
- [ ] Task 3.4: Write repeat/volta test

### Milestone 4 Checklist

- [ ] Task 4.1: Implement direction container
- [ ] Task 4.2: Implement dynamics
- [ ] Task 4.3: Implement wedge (crescendo/decrescendo)
- [ ] Task 4.4: Implement metronome
- [ ] Task 4.5: Implement notations container
- [ ] Task 4.6: Implement articulations and fermata

### Milestone 5 Checklist

- [ ] Task 5.1: Implement lyrics
- [ ] Task 5.2: Implement ornaments
- [ ] Task 5.3: Implement technical marks
- [ ] Task 5.4: Implement score header (work, identification)
- [ ] Task 5.5: Write comprehensive integration test suite

### Final Validation

- [ ] All tests pass
- [ ] Output validates with `xmllint --valid`
- [ ] Open test files in MuseScore without errors
- [ ] Document any deferred features or known limitations
- [ ] Update bootstrap document with Phase 2 completion status

---

## Success Criteria

Phase 2 is complete when:

1. **Functional:** `fermata::musicxml::emit(&score)` returns valid MusicXML 4.0
2. **Correct:** Output displays correctly in MuseScore 4
3. **Tested:** Comprehensive unit and integration tests pass
4. **Documented:** Public API has doc comments
5. **Idiomatic:** Code follows Rust best practices (agents will ensure this)

---

## Reference Resources

- **MusicXML 4.0 Spec:** <https://www.w3.org/2021/06/musicxml40/>
- **MusicXML XSD:** <https://github.com/w3c/musicxml> (schema/ directory)
- **MusicXML Tutorial:** <https://www.w3.org/2021/06/musicxml40/tutorial/>
- **quick-xml docs:** <https://docs.rs/quick-xml/latest/quick_xml/>

---

*Document version: 2026-01-31*
*Target: Claude Code with Rust-SKILL.md agents*
