# CC A refinement — semantic locations and wrapper contracts

Issued 2026.12.28, Project03 / Arc02 / Slice01, iteration 01. Execute this correction of cc-prompt.md and return to CDC. Reviewed source faee987629c63ac78063804cdd3fd363fdeceda4, including foundations 73b1ef6/58860b5 and IR test cleanup e6da514. Requested model/role and ownership remain unchanged. This is the first refinement; no new full audit. No source integration, remote action or edits outside A-owned files.

Read required-full: this prompt, initial cc-prompt.md, current slice-plan/ledger and cdc-verification.md. Preserve accepted root policies and existing source/plan authority. Record actual source/dirty state, complete required reads and concise contract readback in existing return; proceed after coherent intake without new approval. Source changes remain A lang/IR/lib and named owned tests, current project03-lang worktree/index/target. Do not alter B parser foundation or implement another lexer. Use existing SpannedSexpr contract and coordinate an exact additive need only if one is discovered.

## L005 / FER-A-014 — attach the interpreted node's span

Independent CDC witness at faee987:

```text
(score (ignored (note z4 :q)) (part :piano (measure (note z4 :q))))
```

The actual interpreted invalid token starts at byte 58. Current WithSpan starts at byte 22, inside ignored input. lang/compiler.rs error_range descends every subtree, reruns validators and compares error.to_string; this can attribute an error to a node the interpreter never evaluated. Do not preserve global error-string matching or replace it with source substring search.

Recommended shape: propagate the source-node context at actual recognized score→part→measure→event interpretation/validation calls. Private contextual helpers can wrap the exact failing child/argument before bubbling, while existing public context-free signatures and editable AST remain unchanged. Only traverse branches the real interpreter consumes; unknown ignored forms never supply diagnostics for later errors. Compile-time semantic checks use the same actual node correspondence. Root fallback is allowed only when no narrower actual node exists, not for known invalid pitch/duration/voice/staff. Reuse the shared parser-span tree; no global/thread-local context and no competing grammar.

Test the exact ignored-subtree witness with expected 58..60 and underlying InvalidPitch. Add a multiline variant with preceding Unicode, duplicate invalid spellings and ignored forms; assert exact UTF-8 byte range plus one-based human line/column at the interpreted token. Preserve the earlier ordinary invalid second-note test, direct-AST typed errors, lexically invalid input and valid unknown-form compatibility. Exercise public parse/check/lang compile entrypoints as applicable. A source scan must show the failing node is carried by actual interpretation, not selected after the fact by matching diagnostics.

## L006 — document legacy invariant failures

Existing signatures of lang/duration.rs compile_duration_divisions and compile_duration_divisions_with now delegate to checked APIs and may panic. Add explicit public # Panics sections describing zero divisions/unsupported arithmetic capacity and point callers to the additive fallible API; do the same for defaults.rs duration_to_divisions and other changed legacy infallible wrappers. All text parsing/compilation still uses checked paths and returns typed errors. Do not introduce panics on user input to satisfy the documentation. Cite applicable verified Rust IDs in the new refactoring commit (AP-06/ID-13 and relevant documentation/error rule).

Independent tests at faee987 already passed 4,027 library tests and 60 doctests, with 18 historical ignored. These observations stay at that revision. Rerun focused new diagnostics tests, actual language fidelity suite and affected full/native checks after correction; report unchanged B/REPL baseline warnings separately instead of lowering flags. Return exact commit/files, current L005/L006 evidence and any remaining blocker. Existing accepted unaffected rows may be retained only after CDC reviews the actual delta; source candidate is not accepted until that review. Preserve previous failed witness and initial prompt. Both attribution trailers required.
