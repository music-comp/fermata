# Implement typed score, part, measure and notation modules — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | Create `src/ir/` directory | Inspect IR modules and validation example against task | correctness-grade | V0005 L2605 | open | |  |
| S002 | Create all module files listed above | Inspect IR modules and validation example against task | correctness-grade | V0005 L2606 | open | |  |
| S003 | Update `src/lib.rs` to include `pub mod ir;` | Inspect IR modules and validation example against task | correctness-grade | V0005 L2607 | open | |  |
| S004 | Ensure all files compile without errors (`cargo check`) | Inspect IR modules and validation example against task | correctness-grade | V0005 L2608 | open | |  |
| S005 | Run `cargo fmt` to format code | Inspect IR modules and validation example against task | correctness-grade | V0005 L2609 | open | |  |
| S006 | Run `cargo clippy` and fix any warnings | Inspect IR modules and validation example against task | correctness-grade | V0005 L2610 | open | |  |
