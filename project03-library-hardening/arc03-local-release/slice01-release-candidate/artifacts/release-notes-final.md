# Fermata 0.3.0

Fermata 0.3.0 corrects rhythmic timing, makes supported MusicXML imports editable and improves error reporting in the notation language and REPL.

## Since 0.1.0

This release includes the work from the 0.2 development cycle. Use the high-level Rust API with `fermata::parse` and `fermata::compile`, explore syntax with `fermata show`, or start the interactive REPL with `fermata`. The REPL includes line editing, syntax highlighting, named sessions and searchable history. With the optional `render` feature, you can also preview notation in the terminal and work with MEI and MIDI output.

## Music and notation

- Triplets now use elapsed time. With 960 divisions per quarter, three eighth notes in a 3:2 tuplet each take 320 divisions and together fill one quarter note. Dotted durations retain their dots. Checked duration helpers round once at the output resolution.
- Attribute changes stay in measure order. The compiler preserves supported repeats, endings, lyrics, ornaments and dynamic markings. Invalid durations, conflicting IDs, out-of-range voices and unsupported forms now produce errors in cases that previously fell back to defaults.
- Diagnostic locations follow the expression being compiled, including notes inside tuplets.

## Import and conversion

Run `fermata import score.musicxml -o score.fm` and then `fermata check score.fm`. The default import reconstructs editable notation for a conservative subset of MusicXML partwise scores. It recompiles the result and checks the XML before writing. Unsupported notation, layout or metadata can cause a refusal, even for musically equivalent XML. Keep the original XML.

Scripts that read the previous structural representation can use `fermata import --format structural`. The structural output carries additional metadata and uses a different grammar from editable source. Consumers of S-expressions should check the updated boolean, unsigned-integer, float and metadata representations.

The XML reader and writer preserve more note, part, staff and editorial information. Text entities are decoded once. Invalid notes and extra content after the document are diagnosed. Full MusicXML conformance remains outside the supported subset.

The XML reader and writer now preserve custom appearance values and verse metadata. Unsupported credit links and bookmarks now return explicit errors.

## Interactive use

The REPL keeps a session alive after recoverable command errors. Successful score evaluation replaces the active score, while failures leave it intact. History filtering, multiline input and render overrides have additional checks. The CLI handles closed output pipes quietly and still reports file errors.

## Installation and compatibility

Use `cargo install fermata --version 0.3.0 --locked` or add `fermata = "0.3"` to your dependencies. The locked default build uses Rust 1.85 or later. The optional `render` feature requires Rust 1.87 or later and uses the published Verovioxide crate.

Before updating saved scores, recheck the timing of existing tuplets and dotted notes. Use the checked duration APIs when working with unvalidated values. The legacy infallible wrappers can panic on invalid inputs.
