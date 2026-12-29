# Primary integration review at 7a8097c

Fermata source baseline a428412. I compared the accepted language and conversion branches with their integration commits, reran the operator-facing probes and checked the audit index against the following repair groups. The groups cover 42 distinct root IDs. This is the primary integrator’s record. CDC independently reviews my runtime, tooling, conversion supplements and the assembled source.

## Integration identity

- Shared duration 73b1ef6 and parser 0c5b744 became 9e936f0 and f8f053b exactly once. The duplicate foundation commits 2bb9fb5 and 58860b5 had identical Git trees to their counterparts.
- The language integration ended at 94253fe. Its language, IR, library root and parser paths compared equal to a030186. The conversion integration ended at 5a5d379. Its XML, S-expression and conversion integration test paths compared equal to 37ca054.
- Only the named import, README, CLI and structural fidelity paths changed between 5a5d379 and 7a8097c. The library root adds the fidelity test module. Neither main nor planning was merged.

## Root reconciliation

Paths below are relative to the fermata crate. L denotes src/lang/fidelity_tests.rs, X denotes src/musicxml/parser/conversion_tests.rs, F denotes src/fidelity_tests.rs and C denotes tests/conversion_bounds.rs.

| Root IDs | Repair and evidence to reproduce |
|---|---|
| FER-A-001, FER-A-006, FER-B-005 | ir/duration, lang/tuplet and musicxml/divisions. L elapsed timing and brackets, C checked adapters, X invalid domains. Three eighth-note triplets at 960 produce 320 each. |
| FER-A-002, FER-A-005, FER-A-016 | lang/duration and note-family consumers. L invalid slot, alias, dot and dynamic controls. |
| FER-A-003, FER-A-004, FER-A-013 | lang/pitch, note and attributes. L Unicode, checked narrowing, numeric bounds and invalid key controls. |
| FER-A-007, FER-A-008, FER-A-011 | lang/measure, score and part. L repeat and ending, ordered attributes, defaults, ID collisions. |
| FER-A-009, FER-A-012, FER-A-014 | lang/compiler and form consumers. L check/compile agreement, direct AST checks, ignored subtree and nested tuplet span witnesses. Corrected offsets 58..60 and 60..62 in the two review witnesses. |
| FER-A-010, FER-A-015 | L typed lyric and chord ornament XML, direct marks, explicit rejection of unsupported standalone marks. |
| FER-B-001, FER-B-003, FER-B-007, FER-B-008 | musicxml/reader and parser, sexpr/parser. C entity identity and UTF-8 offsets, X malformed domains, empty values, trailing content and source positions. |
| FER-B-002, FER-B-009, FER-B-011 | XML owners, X field and direct emission tests, F grace, tuning, style, bracket, slide, playing techniques and playback cases. Independent attribute-boundary reproducer returns cue, an explicit error for an unrepresentable repeat count 2, and beat-repeat slashes 3. |
| FER-B-004, FER-B-006, FER-B-010 | Typed sexpr converters and printer. C primitive text round trips. F checks named instrument and MIDI data, layout and credit text, editorial details, lyric and notation content. Existing score dialects remain separate. |
| RUN-01 | src/import.rs and tests/cli_import.rs. Nine real-process cases including editable and structural formats, chronology, changed divisions, malformed tuplets and untouched file on rejection. |
| RUN-02, RUN-03, RUN-04 | repl/mod.rs and commands. Input-loop/session-state and empty-manager tests, command history and retained score after failure. |
| RUN-05, RUN-06, RUN-07 | repl/query, history and commands. Boundaries on duration multiplication, serialized timestamps and filter ranges with explicit all override. |
| RUN-08, RUN-09, RUN-10 | repl/input, session and tests/cli_output.rs. Escaped input, comment boundaries, shared render options, closed consumer and actual file errors. |
| OPS-01, OPS-03 | Makefile and safe local doubles. 32 controls with Dash/Bash covering confirmation, destination, failures, installer, coverage and dry run. |
| OPS-02, OPS-04, OPS-05 | Workflow, Makefile, manifests, README and packaged licenses. Locked 1.85 default and 1.87 render checks, enforced no-default line floor, strict docs and package inspection. |

## Interpretation

A passing printed/parsed pair alone cannot prove that a field was retained. The additional fixtures assert independent supplied values, XML shapes or typed data. Initial failures exposed missing movement, name-display, group, MIDI-device, credit, note playback, measure-style, direction and editorial data. The affected checks passed after the repairs. MusicXML remains a supported subset. The default importer is deliberately strict about reconstructing equivalent XML and supports only editable constructs it can verify. Render coverage and interactive terminal ergonomics are outside the no-default library line metric. No GitHub, registry or remote Git writes were made.
