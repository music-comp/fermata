# MusicXML emitter — historical ledger

[Plan and change evidence](arc-plan.md) · [Source key](../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result. Child entries index scope only. Composition and any review of findings remain unverified.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A001 | M1 · XML writer, divisions and score skeleton | [Inspect milestone checks](slice01-writer-foundation/ledger.md) | correctness-grade | V0007 | open | | See slice for attested scope |
| A002 | M2 · Attributes, notes and the Twinkle fixture | [Inspect milestone checks](slice02-notes-attributes/ledger.md) | correctness-grade | V0007 | open | | See slice for attested scope |
| A003 | M3 · Voice movement, repeats and voltas | [Inspect milestone checks](slice03-voices-barlines/ledger.md) | correctness-grade | V0007 | open | | See slice for attested scope |
| A004 | M4 · Dynamics, metronome, wedges and articulations | [Inspect milestone checks](slice04-directions-notations/ledger.md) | correctness-grade | V0007 | open | | See slice for attested scope |
| A005 | M5 · Lyrics, ornaments, technical marks and score header | [Inspect milestone checks](slice05-extended-emission/ledger.md) | correctness-grade | V0007 | open | | See slice for attested scope |
| A006 | Clone repository: `git clone ssh://git@codeberg.org/oxur/fermata.git` | Inspect preflight | correctness-grade | V0007 L965 | open | |  |
| A007 | Run existing tests: `cargo test` | Inspect preflight | correctness-grade | V0007 L966 | open | |  |
| A008 | Read through `src/ir/` to understand existing types | Inspect preflight | correctness-grade | V0007 L967 | open | |  |
| A009 | Add `quick-xml = "0.37"` to Cargo.toml | Inspect preflight | correctness-grade | V0007 L968 | open | |  |
| A010 | All tests pass | Use final validation procedure | correctness-grade | V0007 L1011 | open | |  |
| A011 | Output validates with `xmllint --valid` | Use final validation procedure | correctness-grade | V0007 L1012 | open | |  |
| A012 | Open test files in MuseScore without errors | Use final validation procedure | correctness-grade | V0007 L1013 | open | |  |
| A013 | Document any deferred features or known limitations | Use final validation procedure | correctness-grade | V0007 L1014 | open | |  |
| A014 | Update bootstrap document with Phase 2 completion status | Use final validation procedure | correctness-grade | V0007 L1015 | open | |  |
| A015 | **Functional:** `fermata::musicxml::emit(&score)` returns valid MusicXML 4.0 | Compare score output and validation tests | serious | V0007 L1023 | open | |  |
| A016 | **Correct:** Output displays correctly in MuseScore 4 | Compare score output and validation tests | serious | V0007 L1024 | open | |  |
| A017 | **Tested:** Comprehensive unit and integration tests pass | Compare score output and validation tests | serious | V0007 L1025 | open | |  |
| A018 | **Documented:** Public API has doc comments | Compare score output and validation tests | serious | V0007 L1026 | open | |  |
| A019 | **Idiomatic:** Code follows Rust best practices (agents will ensure this) | Compare score output and validation tests | serious | V0007 L1027 | open | |  |
