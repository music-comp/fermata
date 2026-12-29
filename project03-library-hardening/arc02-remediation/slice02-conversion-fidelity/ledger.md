# Repair slice ledger

Self-checks are attested; no source change is independently accepted until CDC reproduces affected evidence. Preserve all roots and zero-silent-loss contracts.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| B001 | XML text/entities and modeled known fields preserved or rejected contextually | Exact nondefault both-direction field tests including B011,unknown-extension controls | serious | FER-B-001/002/009/011 | open | | |
| B002 | Malformed/complete-document and Unicode error boundaries safe | Zero/missing/conflicting notes,grace controls,legal tails/second-root and UTF-8 errors with position | serious | FER-B-003/007/008 | open | | |
| B003 | Primitive values survive actual text round trips | False nil,u64/usize extrema tagged unsigned,finite ±1e20/negative zero and malformed controls | serious | FER-B-004 | open | | |
| B004 | Shared arithmetic consumed without duplicated policy or signature break | Exact A foundation hash;try/wrapper u32 adapters;rounding/overflow/non-double-scaling tests | serious | FER-B-005/A001 | open | | |
| B005 | All existing modeled note/score structural fields preserved in each public dialect | Typed/printed/reparsed field/multiplicity assertions and positive grammar controls | serious | FER-B-006/010 | open | | |
| B006 | Owned candidate preserves APIs and passes applicable native gates | Named commits,fidelity tests,lint/full features,strict docs,coverage with limits | serious | AGENTS/compatibility | open | | |
| B007 | Independent review and integration/closure complete | CDC actual diff/witness review;root mapping and closing retrospective | serious | Autonomous | open | | |
