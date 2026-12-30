# Fermata planning

The assistant is Sofie (she/her). Fermata is a Rust notation DSL with a MusicXML pipeline and an interactive REPL.

The Operator chose the orphan `planning` branch at `.worktrees/planning`. Keep source, examples and user documentation in the implementation checkout. Keep historical research, plans, prompts, ledgers and review records on planning. Never merge planning into main.

This is the planning-only worktree. Use the current collaboration-framework, starting with the project-management guides README for planning or closure. Read the [migration record](artifacts/migration.md) and the relevant pair below, then follow the arc and slice links.

- project01-fermata-language · [project plan](project01-fermata-language/project-plan.md) · [ledger](project01-fermata-language/ledger.md)
- project02-interactive-framework · [project plan](project02-interactive-framework/project-plan.md) · [ledger](project02-interactive-framework/ledger.md)
- project03-library-hardening · [project plan](project03-library-hardening/project-plan.md) · [ledger](project03-library-hardening/ledger.md)
- project04-explicit-key-policy · [project plan](project04-explicit-key-policy/project-plan.md) · [ledger](project04-explicit-key-policy/ledger.md)

The import ends at e369143, Phase 6a M3. The `historical-unaccepted` status means implementation evidence exists and acceptance is open. Archived prompts, old paths, check marks and next steps are historical evidence. No imported historical assignment is active. Project03 is closed. Duncan accepted Project04 at fe073a5 on 2026.12.30 and it is closed; its separate release authorization and pending execution receipts are recorded in the [closing report](project04-explicit-key-policy/closing-report.md#operator-acceptance-and-separate-release-authorization). Issued Project04 guidance remains historical. Use the [source inventory](artifacts/sources.tsv) to resolve old references. Project03 was the next unused identifier at migration.

Use `projectNN-<slug>/arcNN-<slug>/sliceNN-<slug>/` for documented work. Plans are `project-plan.md`, `arc-plan.md` and `slice-plan.md`, each beside `ledger.md`. Preserve issued `cc-prompt.md` and numbered `cc-prompt-iterationNN.md` siblings. Record actual closure and review beside the owning plan using `closing-report.md` and the workflow-specific verification file (default `cdc-verification.md`). Keep supporting material in the owning `artifacts/`, using the worktree root only across projects. No self-acceptance or retroactive close records.

## Commit attribution

Every future assistant-authored commit on implementation or planning branches, including migration commits, must contain both trailers below, separated from the message body by a blank line.

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```
