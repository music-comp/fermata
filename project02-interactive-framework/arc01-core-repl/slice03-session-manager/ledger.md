# 6a-2 · Session identity, state, manager and commands — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | `SessionManager` creates, lists, switches, and queries sessions | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L430 | open | |  |
| S002 | Each session owns an independent score (`ScorePartwise`), environment, display mode, render options, dark mode setting, and Lisp-style history variables | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L431 | open | |  |
| S003 | `:session new <name>` creates a named session and makes it active | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L432 | open | |  |
| S004 | `:session list` shows all sessions with `*` marking the active one | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L433 | open | |  |
| S005 | `:session switch <id>` switches the active session; all state is preserved | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L434 | open | |  |
| S006 | `:session info` displays session metadata, part count, and current index | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L435 | open | |  |
| S007 | The prompt displays `𝄐 [session-name] [n] ❱` with live session name and index | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L436 | open | |  |
| S008 | Evaluating a complete `(score ...)` expression updates the active session's score | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L437 | open | |  |
| S009 | The history index advances on each expression (including errors) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L438 | open | |  |
| S010 | Session slugs are generated from names (lowercase, hyphenated, unique) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L439 | open | |  |
| S011 | `Environment` holds `current_part` (wired) and placeholder fields for future use | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L440 | open | |  |
| S012 | All existing display modes, Lisp-style history variables, dark mode, and render options continue to work per-session | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L441 | open | |  |
| S013 | Switching sessions restores all per-session state (display mode, history variables, score, etc.) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L442 | open | |  |
| S014 | A default session is created on startup | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L443 | open | |  |
| S015 | All unit tests and integration tests pass | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0032 L444 | open | |  |
