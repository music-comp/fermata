# 6a-1.5 · Terminal interaction, rendering and display state — historical ledger

[Plan and change evidence](slice-plan.md) · [Source key](../../../artifacts/sources.tsv)

This migration indexes surviving obligations. No contemporary framework ledger or independent disposition was recovered. All rows remain open. Verification routes and significance are editorial indexing aids. The original wording, task context and checks govern. Empty evidence cells mean no accepted result.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S001 | REPL lives in `crates/fermata/src/repl/` within the `fermata` crate | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L367 | open | |  |
| S002 | `fermata` binary defaults to REPL when no subcommand is given | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L368 | open | |  |
| S003 | reedline provides line editing, Ctrl-R history search, file-backed history | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L369 | open | |  |
| S004 | Multi-line input works via `FermataValidator` (unbalanced parens trigger continuation) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L370 | open | |  |
| S005 | Syntax highlighting: rainbow parens, keywords, notes, strings, numbers, comments | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L371 | open | |  |
| S006 | Chat input uses `/` prefix with MUD-style subcommands (`/say`, `/em`, `/me`) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L372 | open | |  |
| S007 | Prompt displays `𝄐 [n] ❱` with incrementing line counter and color support | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L373 | open | |  |
| S008 | Continuation prompt displays `───▷` | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L374 | open | |  |
| S009 | Display modes: `:set display <sexpr\|musicxml\|mei\|midi\|png\|silent>` | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L375 | open | |  |
| S010 | Lisp-style history: `*`, `**`, `***` (results) and `+`, `++`, `+++` (expressions) | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L376 | open | |  |
| S011 | History values accessible as bare symbols in expression context | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L377 | open | |  |
| S012 | `:settings` shows current display mode, dark mode, render options | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L378 | open | |  |
| S013 | `:clear` clears terminal, `:banner` re-shows startup banner | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L379 | open | |  |
| S014 | Help system with topics: `:help commands`, `:help expressions`, `:help chat` | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L380 | open | |  |
| S015 | `ReplConfig` loaded from TOML with confyg, supports custom banner files | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L381 | open | |  |
| S016 | [render feature] Verovio rendering to MEI, MIDI, PNG | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L382 | open | |  |
| S017 | [render feature] Terminal image display via Kitty, iTerm2, Sixel, or block characters | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L383 | open | |  |
| S018 | [render feature] Dark mode auto-detection and manual override | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L384 | open | |  |
| S019 | All unit tests pass in each module | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L385 | open | |  |
| S020 | No separate `fermata-repl` crate exists | Check the stated result against the milestone tests and REPL transcript | correctness-grade | V0034 L386 | open | |  |
| S021 | `cargo build` - builds without render feature | Check the stated result against the verification example | correctness-grade | D0008 L236 | open | |  |
| S022 | `cargo build --features render` - builds with rendering | Check the stated result against the verification example | correctness-grade | D0008 L237 | open | |  |
| S023 | `:set display png` + expression - shows rendered notation | Check the stated result against the verification example | correctness-grade | D0008 L238 | open | |  |
| S024 | `:render` - renders last result | Check the stated result against the verification example | correctness-grade | D0008 L239 | open | |  |
| S025 | `:export test.png` - creates PNG file | Check the stated result against the verification example | correctness-grade | D0008 L240 | open | |  |
