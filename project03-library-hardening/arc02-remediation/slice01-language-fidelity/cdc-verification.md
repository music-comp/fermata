# A review — faee987, 2026.12.28

Independent reviewer CDC, source author Luna A. Source pinned in git-archive copy /private/tmp/fermata-cdc-A.b6hdz43a; own source and CDC-owned target/cache, no changing A worktree used. Read foundation arithmetic/parser diffs, actual A change algorithms and all fidelity tests. Independent all-feature test run passed 4,027 library tests and 60 doctests,18 ignored; binary0 tests. No current full coverage, strict docs or all-target clean claim (known foreign baseline obligations retained).

L001 shared rational API/rounding/domain checks and L002 duration/tuplet/alias, L003 direct/numeric/identity, L004 ordering/marks/field survival source/tests reviewed without a blocking defect in this pass. L005 fails exact source-node attribution: `(score (ignored (note z4 :q)) (part :piano (measure (note z4 :q))))` returns WithSpan22..24 but actual interpreted invalid token is58..60. Independent typed probe compiled against freshly built candidate rlib confirmed this, not inferred from passing tests. Whole-tree diagnostic-text matching selects an ignored node. Existing test covers an invalid second note but not an earlier ignored duplicate.

L006 also lacks explicit # Panics documentation for changed legacy infallible duration wrappers. Preserve signatures/checked user paths; document programmer-invariant compatibility behavior. L007 closure stays open. Verdict: return for first refinement, current cc-prompt-iteration01.md; no full A acceptance. Source fixes/actual delta will be independently reviewed and affected evidence rerun. These are existing FER-A-014/documentation obligations, not a new audit or iteration reset.


## Iteration 01 review — abd4d94

Independent immutable archive /private/tmp/fermata-cdc-A1.bw11hil_; all features passed 4,038 library/60 doctests,18 ignored. Original exact witness now58..60; # Panics/fallible links fixed. Actual contextual traversal replaces whole-tree diagnostic matching. One remaining L005 witness is a supported tuplet with second invalid note: `(score (part :piano (measure (tuplet 3:2 (note c4 :8) (note z4 :8)))))` reports29..67, expected60..62. Context currently ends at tuplet's outer event. Return for narrow iteration02; L006 documentation issue resolved, no further source finding in this scoped pass. Unchanged L001–L004 evidence remains valid by inspected delta; final slice gates/closure pending.


## Iteration 02 acceptance — a030186, 2026.12.28

CDC inspected the final three-file delta in lang/{tuplet,measure,fidelity_tests}.rs and independently reran the all-feature suite on immutable /private/tmp/fermata-cdc-A2.qd0__4t8: 4,039 library tests and 60 doctests passed, 18 ignored. Production Clippy with warnings denied passed. Actual tuplet child context follows the consumed ratio position; the exact 60..62 witness and Unicode/ignored-node controls now pass through parse/check/compile. L001–L004 are retained from reviewed unchanged code; L005 and wrapper documentation are resolved. Applicable review rules: AP-06/AP-09, ID-13/ID-28, EH-01–04 and API compatibility.

All 16 A roots are accepted within this slice. Primary independently integrated A at 94253fe, verified byte-identical lang/ir/lib/span inputs and reran 23 focused tests; that is primary composition evidence, not a CDC rerun on the integrated checkout. Strict integrated all-target lint/docs and the 95% floor remain Slice05 obligations. A's isolated coverage is below that floor and is not waived.

### Verification provenance correction

Some earlier archived-candidate checks reused the CDC-owned runtime target across distinct source archives. The original wording “own target” does not mean unique to each archive. A later B correction attempt returned E0432 despite exports present in its archive; this exposed an avoidable verification isolation risk. Reuse is a suspected explanation, not a proven cause. Preserve earlier passing observations with that limitation; do not use them as final composition proof. Primary's independent A source identity/focused checks corroborate this scoped acceptance. Subsequent final B and composition checks use a fresh target per exact snapshot. No source defect was waived because of a build-cache theory.
