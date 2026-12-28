# Core REPL

Evaluate Fermata expressions interactively and keep independent session state and queryable typed history in `crates/fermata/src/repl/`.

Consumes the Phase 5 compiler. The loop is the first usable increment. Typed history is the input to the proposed communications and notebook work.

## Historical sequence

| Slice | Input | Change or output |
|---|---|---|
| [slice01 · 6a-1 · Loop, line editing, classification and evaluation](slice01-repl-loop/slice-plan.md) | Language compiler | 82d1973 |
| [slice02 · 6a-1.5 · Terminal interaction, rendering and display state](slice02-terminal-ux/slice-plan.md) | 6a-1 | cb785a1 9e9308e 6f3ba16 7bfb8da 41eac4f 9756e77 4e1d9d1 9e05003 a534e4d 05f8c50 6eab960 33ac880 a75ede6 313c842 |
| [slice03 · 6a-2 · Session identity, state, manager and commands](slice03-session-manager/slice-plan.md) | 6a-1.5 | c80f456 |
| [slice04 · 6a-3 · Per-session history, filters and prompt synchronization](slice04-typed-history/slice-plan.md) | 6a-2 | e369143 |

The [session brief](artifacts/planning-brief.md) requests planning for M1–3. 82d1973 already uses reedline and a slash chat stub. The M1.5 document records practice retrospectively. 427dcd9 rewrote M2/M3, then 18e6bc8 and aab94c9 refined them respectively. The original crate split and rustyline instructions are historical.

[Arc ledger](ledger.md) · [Diff and date index](../../artifacts/changes.md) · [Project roadmap](../project-plan.md)

## Supporting records

- [planning-brief](artifacts/planning-brief.md)

## Version History

2026-12-28 · v1.0 · Part I reconstruction from the retained milestones and change history at `e369143`. No historical gate was adjudicated.
