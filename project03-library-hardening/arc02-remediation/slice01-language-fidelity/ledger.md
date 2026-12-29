# Repair slice ledger

Self-checks are attested; no source change is independently accepted until CDC reproduces affected evidence. Preserve all roots and zero-silent-loss contracts.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| L001 | Foundation-only checked rational owner delivered with exact agreed API | Inspect ir/duration.rs plus independent exact/zero/large/rounding tests; foundation commit isolated | serious | A001/B005 shared contract | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at a030186 |
| L002 | Duration vocabulary/dots/tuplets and dynamics preserve intent | Text and direct API oracles in prompt; ratios, brackets and aliases exact | serious | FER-A-001/002/005/006/016 | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at a030186 |
| L003 | Unicode/numeric/direct-state and part identities validate | Boundary/direct-versus-text and unique-list/body ID tests | serious | FER-A-003/004/011/012/013 | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at a030186 |
| L004 | Timing order, endings and populated AST marks/lyrics survive or explicitly reject | Exact chronology/barline/lyric/chord-ornament and standalone mark tests | serious | FER-A-007/008/010/015 | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at a030186 |
| L005 | Check/compile semantics and source spans agree | Incomplete tempo rejection, Allegro control, duplicate/Unicode/multiline exact semantic spans | serious | FER-A-009/014 | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at a030186 |
| L006 | Owned changes preserve APIs and pass applicable native gates | Named commit diff, focused/full tests,lint,strict docs,coverage with baseline failures explicit | serious | AGENTS/compatibility | done | [CDC review](cdc-verification.md) · reproduced | Integrated gates remain Slice05 |
| L007 | Independent review, root handoff and closure complete | CDC actual diff/witness review; 42-root mapping and closing retrospective | serious | Autonomous | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at a030186 |
