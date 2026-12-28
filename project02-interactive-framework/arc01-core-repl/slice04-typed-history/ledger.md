# 6a-3 · Per-session history, filters and prompt synchronization — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | `HistoryEntry` struct with private fields accessed via `index()`, `timestamp()`, and `kind()` methods | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L699 | open | |  |
| S002 | `EntryKind` has all five variants (Eval, Command, AiMessage, UserMessage, System) — only Eval and Command are created by the REPL loop in this milestone | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L700 | open | |  |
| S003 | Every expression evaluation creates an Eval entry in the active session's history | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L701 | open | |  |
| S004 | Every command execution creates a Command entry in the active session's history | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L702 | open | | e369143 excludes quit |
| S005 | Lisp-style history variables (`*`, `**`, `***`, `+`, `++`, `+++`) continue to work alongside indexed history | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L703 | open | |  |
| S006 | `:history` shows the last 20 entries (default) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L704 | open | |  |
| S007 | `:history 10:20` shows entries in the specified index range | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L705 | open | |  |
| S008 | `:history --code` shows only Eval entries | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L706 | open | |  |
| S009 | `:history --grep <pat>` filters by case-insensitive substring match | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L707 | open | |  |
| S010 | `:history --since <dur>` filters by time (supports `s`, `m`, `h`, `d` suffixes) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L708 | open | |  |
| S011 | Filters compose: `:history 1:100 --code --grep chord` works | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L709 | open | |  |
| S012 | History indices are monotonic, gapless, and 1-based | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L710 | open | |  |
| S013 | The prompt counter synchronizes with the session's `next_index` | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L711 | open | |  |
| S014 | History entries serialize to JSON (for future persistence) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L712 | open | |  |
| S015 | All unit tests and integration tests pass | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L713 | open | |  |
| S016 | `HistoryEntry` fields are private; entries can only be created through `Session::push_history()` | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0033 L714 | open | |  |
