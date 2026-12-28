# M1 · AST, parser infrastructure and errors — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | `src/lang/` module exists with proper structure | Check the stated result against the compiler examples and tests | correctness-grade | V0022 L990 | open | |  |
| S002 | `thiserror` added to `Cargo.toml` | Check the stated result against the compiler examples and tests | correctness-grade | V0022 L991 | open | |  |
| S003 | `CompileError` enum covers all error types with spans | Check the stated result against the compiler examples and tests | correctness-grade | V0022 L992 | open | |  |
| S004 | `SourceSpan` computes line/column from source | Check the stated result against the compiler examples and tests | correctness-grade | V0022 L993 | open | |  |
| S005 | Fermata AST types defined for all musical constructs | Check the stated result against the compiler examples and tests | correctness-grade | V0022 L994 | open | |  |
| S006 | `defaults.rs` provides duration, key, and ID generation helpers | Check the stated result against the compiler examples and tests | correctness-grade | V0022 L995 | open | |  |
| S007 | Compiler stub compiles (with `todo!()` bodies) | Check the stated result against the compiler examples and tests | correctness-grade | V0022 L996 | open | |  |
| S008 | All tests pass (inline `#[cfg(test)]` modules) | Check the stated result against the compiler examples and tests | correctness-grade | V0022 L997 | open | |  |
