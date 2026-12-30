# Fermata development with Codex

The assistant is Sofie (she/her). Fermata is a Rust notation DSL with a MusicXML pipeline and an interactive REPL.

The Operator chose the orphan `planning` branch at `.worktrees/planning`. Keep source, examples and user documentation in the implementation checkout. Keep historical research, plans, prompts, ledgers and review records on planning. Never merge planning into main.

Read [planning instructions](.worktrees/planning/AGENTS.md) and the relevant plan and ledger first. These are local worktree links. If absent, inspect `git worktree list` and existing planning refs before creating anything.

- project01-fermata-language · [project plan](.worktrees/planning/project01-fermata-language/project-plan.md) · [ledger](.worktrees/planning/project01-fermata-language/ledger.md)
- project02-interactive-framework · [project plan](.worktrees/planning/project02-interactive-framework/project-plan.md) · [ledger](.worktrees/planning/project02-interactive-framework/ledger.md)
- project03-library-hardening · [project plan](.worktrees/planning/project03-library-hardening/project-plan.md) · [ledger](.worktrees/planning/project03-library-hardening/ledger.md)
- project04-explicit-key-policy · [project plan](.worktrees/planning/project04-explicit-key-policy/project-plan.md) · [ledger](.worktrees/planning/project04-explicit-key-policy/ledger.md)

The historical baseline ends at Phase 6a M3. Imported evidence leaves independent acceptance open. The REPL is in `crates/fermata/src/repl/` with reedline. Earlier multi-crate proposals describe design history. The optional render feature uses registry verovioxide 0.3. The locked default build requires Rust 1.85 or newer and rendering requires Rust 1.87 or newer.

## Working practice

Use the current collaboration-framework and its project-management and work-verification guides for scoped planning, assignments and acceptance. Check branch, index and local edits first. Read the relevant source, tests and design rationale. Preserve other changes and stage and commit only named paths. Record architectural changes on planning. Self-checks remain attested until independently reviewed.

For Rust, load rust-guidelines, starting with anti-patterns and core idioms, then relevant topics. Check AP-01 through AP-20 and cite applicable pattern IDs in reviews and refactoring commits. Match local errors and preserve position or source spans in parsing and building. Document public items. Test before refactoring and after each increment. Use the testing skill, existing fixture helpers and `test_<fn>_<scenario>_<expectation>`. Cover success, errors, boundaries and conversion round trips. Keep the 95% coverage floor and resolve warnings. The legacy coverage notes under `assets/ai/` are supplemental. Check symlinks before assuming a guide is missing and ask before cloning external materials.

## Make targets

Start with `make help`. Run from the implementation root.

- `make build` and `make build-release` clean the bin directory, compile and copy the binary. Protect unrelated outputs.
- `make test` runs all workspace features. `make lint` runs Clippy with warnings denied and checks formatting. `make format` writes changes.
- `make coverage` measures the fermata library without default features. Inspect its reported percentage separately. It does not establish render coverage.
- `make check` combines dependency checks, lint, build and test. `make check-all` substitutes coverage for the test target. Check installation effects first.

## Commit attribution

Every future assistant-authored commit on implementation or planning branches, including migration commits, must contain both trailers below, separated from the message body by a blank line.

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```
