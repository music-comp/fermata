# CLI redesign · clap, compile/check, show and import — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | `cargo build` - compiles without errors | Check the stated result against the verification example | correctness-grade | D0007 L216 | open | |  |
| S002 | `cargo test` - all tests pass | Check the stated result against the verification example | correctness-grade | D0007 L217 | open | |  |
| S003 | `fermata --version` - prints version | Check the stated result against the verification example | correctness-grade | D0007 L218 | open | |  |
| S004 | `fermata --help` - shows all commands | Check the stated result against the verification example | correctness-grade | D0007 L219 | open | |  |
| S005 | `fermata compile --help` - shows compile options | Check the stated result against the verification example | correctness-grade | D0007 L220 | open | |  |
| S006 | `fermata show targets` - lists output formats | Check the stated result against the verification example | correctness-grade | D0007 L221 | open | |  |
| S007 | `fermata show durations` - lists duration symbols | Check the stated result against the verification example | correctness-grade | D0007 L222 | open | |  |
| S008 | `fermata compile score.fm -o out.xml` - produces MusicXML | Check the stated result against the verification example | correctness-grade | D0007 L223 | open | |  |
| S009 | `echo '(score ...)' \| fermata compile` - stdin works | Check the stated result against the verification example | correctness-grade | D0007 L224 | open | |  |
| S010 | `fermata check score.fm` - validates without output | Check the stated result against the verification example | correctness-grade | D0007 L225 | open | |  |
