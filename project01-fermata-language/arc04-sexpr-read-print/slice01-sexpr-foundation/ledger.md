# M1 · S-expression AST, parser, printer and conversion traits — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | `Sexpr` AST type with Symbol, String, List variants | Check the stated result against conversion examples and round-trip tests | correctness-grade | V0015 L1228 | open | |  |
| S002 | `nom`-based parser handles symbols, strings, lists, comments | Check the stated result against conversion examples and round-trip tests | correctness-grade | V0015 L1229 | open | |  |
| S003 | Pretty-printer produces readable, properly-indented output | Check the stated result against conversion examples and round-trip tests | correctness-grade | V0015 L1230 | open | |  |
| S004 | `ToSexpr` and `FromSexpr` traits defined | Check the stated result against conversion examples and round-trip tests | correctness-grade | V0015 L1231 | open | |  |
| S005 | All `src/ir/common.rs` types implement both traits | Check the stated result against conversion examples and round-trip tests | correctness-grade | V0015 L1232 | open | |  |
| S006 | Round-trip tests pass for all common types | Check the stated result against conversion examples and round-trip tests | correctness-grade | V0015 L1233 | open | |  |
| S007 | Error types provide clear, actionable messages | Check the stated result against conversion examples and round-trip tests | correctness-grade | V0015 L1234 | open | |  |
