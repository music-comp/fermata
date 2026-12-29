# CC A refinement — consumed tuplet child location

Issued 2026.12.28, Project03 / Arc02 / Slice01, iteration 02, predecessor cc-prompt-iteration01.md. Execute this narrow remaining L005 / FER-A-014 correction and return to CDC. Reviewed source abd4d9448c66b1c9b2b5b3aba1bb1f731ab9c69d. Initial/iteration01 policies, readings, ownership, checked APIs and all independent/publication gates remain; no new audit or source scope. This is second refinement of the same slice.

Required-full: this packet, current slice-plan/ledger/cdc-verification, iteration01 and initial prompt's binding source/return constraints. Record current source state and short readback in existing return. Existing exact loaded governing context can be retained; recover missing/truncated required text before dependent work. No agents, B edits, source integration or remote actions.

CDC independently reran all features at abd4d94:4,038 library/60 doctests passed,18 ignored. Original ignored-subtree witness now correctly reports58..60 and legacy wrapper documentation is fixed. These improvements remain valid pending actual correction delta review.

Remaining concrete witness:

```text
(score (part :piano (measure (tuplet 3:2 (note c4 :8) (note z4 :8)))))
```

Actual invalid pitch is byte60..62; current WithSpan is the whole tuplet29..67. Source context follows score/part/measure but parse_tuplet_form consumes its note/rest/chord children without the child context. This is an already-supported nested event and the same nested diagnostic obligation, not a new semantic feature.

Extend existing local context through the tuplet's actual consumed children. Recommended shape: private contextual tuplet parser behind unchanged public wrapper; measure's contextual element path passes tuple-node context, and argument index accounting includes head plus ratio tokens actually consumed. Wrap the real nested note/rest/chord parse/validation error at its child context before bubbling. Use existing SourceContext/SpannedSexpr; no global scans, diagnostic-message matching or independent lexer. Existing context-free/direct-AST calls stay typed and unlocated.

Test exact60..62 through public parse/check/lang compile, with underlying InvalidPitch; a multiline/Unicode-prefix nested tuplet variant; valid three ratio spellings and chord/rest controls; ratio-invalid errors remain useful at their actual form. Preserve iteration01 ignored-subtree58..60 and all prior fidelity tests. No additional broad source rewrite required. Rerun focused diagnostics/fidelity and affected native tests; unrelated baseline gates remain disclosed. Return exact named commit and results with both required attribution trailers. Do not mark accepted; CDC independently reviews affected delta and retains unchanged evidence only with rationale.
