# M1 · Reader, value parsers and error positions — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | Module compiles | Task 1.1 examples and parser tests | correctness-grade | V0009 L144 | open | |  |
| S002 | `fermata::musicxml::parse()` is callable (can return placeholder error) | Task 1.1 examples and parser tests | correctness-grade | V0009 L145 | open | |  |
| S003 | `ParseError` has all variants with Display impl | Task 1.1 examples and parser tests | correctness-grade | V0009 L146 | open | |  |
| S004 | All unit tests pass | Task 1.2 examples and parser tests | correctness-grade | V0009 L426 | open | |  |
| S005 | `read_text()` correctly handles nested elements (error) | Task 1.2 examples and parser tests | correctness-grade | V0009 L427 | open | |  |
| S006 | `skip_element()` handles arbitrary nesting depth | Task 1.2 examples and parser tests | correctness-grade | V0009 L428 | open | |  |
| S007 | Position tracking works for error messages | Task 1.2 examples and parser tests | correctness-grade | V0009 L429 | open | |  |
| S008 | All unit tests pass | Task 1.3 examples and parser tests | correctness-grade | V0009 L895 | open | |  |
| S009 | Every enum used in Phase 2 emitter has a corresponding parser | Task 1.3 examples and parser tests | correctness-grade | V0009 L896 | open | |  |
| S010 | Parsers handle leading/trailing whitespace | Task 1.3 examples and parser tests | correctness-grade | V0009 L897 | open | |  |
| S011 | Parsers return descriptive error messages | Task 1.3 examples and parser tests | correctness-grade | V0009 L898 | open | |  |
| S012 | All unit tests pass | Task 1.4 examples and parser tests | correctness-grade | V0009 L1426 | open | |  |
| S013 | Can parse minimal valid MusicXML (part-list + empty measure) | Task 1.4 examples and parser tests | correctness-grade | V0009 L1427 | open | |  |
| S014 | Rejects score-timewise with helpful message | Task 1.4 examples and parser tests | correctness-grade | V0009 L1428 | open | |  |
| S015 | Returns MissingElement error for missing part-list | Task 1.4 examples and parser tests | correctness-grade | V0009 L1429 | open | |  |
| S016 | Skips unknown elements gracefully | Task 1.4 examples and parser tests | correctness-grade | V0009 L1430 | open | |  |
