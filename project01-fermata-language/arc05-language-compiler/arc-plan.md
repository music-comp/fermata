# Fermata language and compiler

Compile musician-facing forms to IR and expose the result via CLI and library.

Consumes the reader, IR and XML emitter. Import also consumes Arc03 and the score printer. Project02 uses the compiler and the binary entry point.

## Historical sequence

| Slice | Input | Change or output |
|---|---|---|
| [slice01 · M1 · AST, parser infrastructure and errors](slice01-language-foundation/slice-plan.md) | IR and reader | c4ee5a6 |
| [slice02 · M2 · Pitch and duration syntax, notes and rests](slice02-core-elements/slice-plan.md) | M1 | 1a1fce6 |
| [slice03 · M3 · Chords, tuplets, grace notes, ties and slurs](slice03-compound-structures/slice-plan.md) | M2 | 4f1e118 |
| [slice04 · M4 · Keys, time, clefs, dynamics, tempo and articulations](slice04-attributes-directions/slice-plan.md) | M2 | 9b9b1f2 |
| [slice05 · M5 · Measures, parts, score assembly and initial CLI](slice05-score-assembly/slice-plan.md) | M1–4 | dcd1a60 |
| [slice06 · CLI redesign · clap, compile/check, show and import](slice06-cli-redesign/slice-plan.md) | M5, plus XML parsing for import | aebb4bf 4ce30b5 |
| [slice07 · Library API · expose the language AST and compilation targets](slice07-library-api/slice-plan.md) | M5 | 3724f48 |

5b73394 corrected all five designs against actual IR shapes. Old 0021–0025 precede the tracked 0022–0026. The two subsequent interface plans have their own checks and commits. They are not new Phase 5 milestones.

[Arc ledger](ledger.md) · [Diff and date index](../../artifacts/changes.md) · [Project roadmap](../project-plan.md)

## Version History

2026-12-28 · v1.0 · Part I reconstruction from the retained milestones and change history at `e369143`. No historical gate was adjudicated.
