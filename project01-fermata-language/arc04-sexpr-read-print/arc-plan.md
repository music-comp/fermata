# IR S-expression reader and printer

Read and print the structural representation in `src/sexpr/` and connect it to typed IR.

Consumes Arc01. The language parser uses the reader. Import uses score printing. See the [format contract](artifacts/ir-format.md) and [type crib sheet](artifacts/ir-types.md).

## Historical sequence

| Slice | Input | Change or output |
|---|---|---|
| [slice01 · M1 · S-expression AST, parser, printer and conversion traits](slice01-sexpr-foundation/slice-plan.md) | Typed IR | 1ab2af8 |
| [slice02 · M2 / 2A · Pitch, durations and beams](slice02-pitch-duration-beam/slice-plan.md) | M1 | 70750f3 |
| [slice03 · M2B · Notes, rests, grace notes and accidentals](slice03-note-types/slice-plan.md) | 2A | 70750f3 |
| [slice04 · M3 · Attribute and direction conversions](slice04-attributes-directions/slice-plan.md) | M1, 2A and 2B | 9e74f4e |
| [slice05 · M4 · Notation, voice and lyric conversions](slice05-notation-voice-lyric/slice-plan.md) | M1–3 | 2c3cacb |
| [slice06 · M5 · Measures, parts and whole scores](slice06-score-structure/slice-plan.md) | M1–4 | 4ce30b5 6a67043 |

0016 includes Note in its title but 0017 separately defines 2B. Both map to 70750f3. M5 lacks a corresponding Phase 4 commit. Later import supplies the printing direction. A full typed score round-trip remains unsubstantiated.

[Arc ledger](ledger.md) · [Diff and date index](../../artifacts/changes.md) · [Project roadmap](../project-plan.md)

## Supporting records

- [ir-format](artifacts/ir-format.md)
- [ir-types](artifacts/ir-types.md)

## Version History

2026-12-28 · v1.0 · Part I reconstruction from the retained milestones and change history at `e369143`. No historical gate was adjudicated.
