# Repair slice ledger

Self-checks are attested; no source change is independently accepted until CDC reproduces affected evidence. Preserve all roots and zero-silent-loss contracts.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| B001 | XML text/entities and modeled known fields preserved or rejected contextually | Exact nondefault both-direction field tests including B011,unknown-extension controls | serious | FER-B-001/002/009/011 | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at 37ca054 |
| B002 | Malformed/complete-document and Unicode error boundaries safe | Zero/missing/conflicting notes,grace controls,legal tails/second-root and UTF-8 errors with position | serious | FER-B-003/007/008 | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at 37ca054 |
| B003 | Primitive values survive actual text round trips | False nil,u64/usize extrema tagged unsigned,finite ±1e20/negative zero and malformed controls | serious | FER-B-004 | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at 37ca054 |
| B004 | Shared arithmetic consumed without duplicated policy or signature break | Exact A foundation hash;try/wrapper u32 adapters;rounding/overflow/non-double-scaling tests | serious | FER-B-005/A001 | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at 37ca054 |
| B005 | All existing modeled note/score structural fields preserved in each public dialect | Typed/printed/reparsed field/multiplicity assertions and positive grammar controls | serious | FER-B-006/010 | done | [Slice05 reentry review](../slice05-composed-coverage/cdc-verification.md) · reproduced | Explicit deferral resolved by primary 7a8097c metadata supplement and independent composed review |
| B006 | Owned candidate preserves APIs and passes applicable native gates | Named commits,fidelity tests,lint/full features,strict docs,coverage with limits | serious | AGENTS/compatibility | done | [CDC review](cdc-verification.md) · reproduced | Integrated gates remain Slice05 |
| B007 | Independent review and integration/closure complete | CDC actual diff/witness review;root mapping and closing retrospective | serious | Autonomous | done | [CDC review](cdc-verification.md) · reproduced | Final scoped acceptance at 37ca054 |
