# 6a-1 · Loop, line editing, classification and evaluation — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | `fermata-repl` crate exists in the workspace and builds (`cargo build -p fermata-repl`) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L919 | open | | Original proposal. Compare M1.5 as built. |
| S002 | `cargo run -p fermata-repl` launches a REPL with a banner and prompt | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L920 | open | | Original proposal. Compare M1.5 as built. |
| S003 | Typing `(score (part :name "Piano" (measure (note c4 :q))))` produces a score summary | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L921 | open | | Original proposal. Compare M1.5 as built. |
| S004 | Typing an invalid expression (e.g., `(note xyz)`) shows a meaningful error | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L922 | open | | Original proposal. Compare M1.5 as built. |
| S005 | `:help` prints command reference | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L923 | open | | Original proposal. Compare M1.5 as built. |
| S006 | `:quit`, `:q`, `:exit`, Ctrl-D all exit cleanly | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L924 | open | | Original proposal. Compare M1.5 as built. |
| S007 | Multi-line input: typing `(score` produces a `..` continuation prompt; completing the expression evaluates it | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L925 | open | | Original proposal. Compare M1.5 as built. |
| S008 | Ctrl-C during multi-line input clears the buffer and returns to the primary prompt | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L926 | open | | Original proposal. Compare M1.5 as built. |
| S009 | `//` input is recognized as chat and shows a "not yet available" stub | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L927 | open | | Original proposal. Compare M1.5 as built. |
| S010 | Line editing works: arrow keys, Ctrl-A/E for home/end, Ctrl-R for history search | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L928 | open | | Original proposal. Compare M1.5 as built. |
| S011 | All unit tests pass (`cargo test -p fermata-repl`) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L929 | open | | Original proposal. Compare M1.5 as built. |
| S012 | Integration tests pass | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L930 | open | | Original proposal. Compare M1.5 as built. |
| S013 | `fermata` crate is unchanged — no modifications to existing code | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0031 L931 | open | | Original proposal. Compare M1.5 as built. |
