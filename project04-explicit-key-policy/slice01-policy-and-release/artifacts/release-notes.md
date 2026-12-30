# Fermata 0.3.1

Fermata can now preserve a score's choice to leave its key unspecified. Existing compilation continues to supply C major by default.

Choose `KeyPolicy::ExplicitOnly` through the new `fermata::compile_with_key_policy` or `fermata::lang::compile_with_key_policy` API. The policy applies to MusicXML and structural S-expression compilation. Explicit keys and later key changes remain intact; time, clef and divisions retain their usual defaults.

The CLI offers the same choice for compilation and editable MusicXML import:

```sh
fermata compile score.fm --key-policy explicit-only -o score.musicxml
fermata import score.musicxml --key-policy explicit-only -o imported.fm
fermata compile imported.fm --key-policy explicit-only -o rebuilt.musicxml
```

Use matching settings when importing and recompiling: the editable source does not record the caller's key policy. `--key-policy default-to-c-major` selects the existing behavior explicitly, and omitting the option keeps that behavior. Structural import remains available for inspection and rejects `--key-policy`, which applies only to compilation and editable import.

Existing `compile`, `compile_to` and language entrypoints, including `CompileOptions { target }` literals, remain compatible. Editable import retains its existing fidelity checks.

This is a local release-note draft for the prepared candidate. Publication remains paused pending Duncan's instruction.
