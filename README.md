# 𝄐 Fermata

[![][build-badge]][build]
[![][crate-badge]][crate]
[![][tag-badge]][tag]
[![][docs-badge]][docs]

[![][logo]][logo-large]

*An S-expression DSL for working with MusicXML*

> *In music, a fermata (𝄐) indicates that a note should be held longer than its written value —
> a pause, a moment of expressiveness left to the performer's discretion.*

Fermata is a Lisp-like domain-specific language for describing musical notation.

## Example

```lisp
;; A simple C major scale
(score
  :title "C Major Scale"
  :composer "Anonymous"
  (part :id "P1" :name "Piano"
    (measure
      (time 4 4)
      (clef :treble)
      (key c :major)
      (note C4 :q)
      (note D4 :q)
      (note E4 :q)
      (note F4 :q))
    (measure
      (note G4 :q)
      (note A4 :q)
      (note B4 :q)
      (note C5 :q))))
```

## Features

### Implemented

| Feature | Description |
|---------|-------------|
| **Compile** | Fermata source → MusicXML |
| **Import** | MusicXML → Fermata source |
| **Check** | Validate Fermata source files |
| **Show** | Built-in reference for durations, pitches, clefs, dynamics, etc. |
| **MusicXML Parser** | MusicXML 4.0 partwise import for supported notation |
| **MusicXML Emitter** | MusicXML 4.0 partwise export for supported notation |
| **REPL** | Interactive notation, sessions, and searchable history |

### Planned

| Feature | Description |
|---------|-------------|
| **LilyPond** | Compile to LilyPond for publication-quality PDF engraving |
| **Macros** | Define reusable patterns like `(cadence :authentic :key c-major)` |
| **Transformations** | `(transpose +2 ...)`, `(invert ...)`, `(retrograde ...)` |
| **Theory-aware** | Built-in knowledge of scales, chords, intervals, voice leading |
| **SVG** | Direct rendering via [verovioxide](https://github.com/music-comp/verovioxide) |

## Installation

The locked build requires Rust 1.85 or later. Enable the optional `render`
feature with Rust 1.87 or later for MEI, MIDI and terminal PNG output via
the published Verovioxide crate. The default build runs without Verovioxide.

```bash
cargo install fermata --locked
```

Or add to your `Cargo.toml`:

```toml
[dependencies]
fermata = "0.3.1"
```

## Usage

### CLI Commands

```bash
# Compile Fermata source to MusicXML
fermata compile score.fm -o score.musicxml

# Import MusicXML to Fermata source
fermata import score.musicxml -o score.fm

# Validate a Fermata file
fermata check score.fm

# Show reference information
fermata show durations
fermata show pitches
fermata show dynamics
fermata show --help  # list all topics

# Machine-readable output
fermata show durations --format json
```

### Opening key policy

Compilation defaults to supplying C major when a part has no opening key.
Use `--key-policy explicit-only` to leave the opening key undeclared.
Explicit keys and later changes remain intact. An omitted key makes no
assertion of tonality and does not cancel an earlier key.

```bash
fermata compile score.fm --key-policy explicit-only -o score.musicxml
fermata import score.musicxml --key-policy explicit-only -o editable.fm
fermata compile editable.fm --key-policy explicit-only -o rebuilt.musicxml
```

Editable import checks its output by recompiling with the selected policy.
The returned notation does not encode that external setting, so use the same
policy when compiling it again. The compatibility default can also be selected
with `--key-policy default-to-c-major`. Structural import does not compile
and rejects an explicitly supplied key policy.

### Stdin/Stdout Support

```bash
# Read from stdin, write to stdout
cat score.fm | fermata compile > score.musicxml

# Convert MusicXML from stdin
cat score.musicxml | fermata import > score.fm
```

### Timing and compatibility

With 960 divisions per quarter note, each eighth note in a 3:2 triplet
takes 320 divisions. Recheck scores that depended on the previous unscaled
tuplet timing. For unvalidated duration inputs, use
`fermata::musicxml::try_calculate_duration` or the checked helpers in
`fermata::ir::duration`. Legacy infallible helpers can panic on invalid
inputs or overflow.

### Editable MusicXML import

By default, `fermata import` produces editable notation for a conservative
subset of partwise scores. Start with a score exported by Fermata. Supported
forms include named parts, title and composer, measures with traditional keys,
simple meters and common clefs, pitched notes, rests, chords and simple tuplets.
The importer recompiles the notation and compares the XML before writing.
It allows indentation, XML prologue and empty-tag differences, and exact
changes of divisions per quarter note. It can reject equivalent scores with
different attributes, metadata, layout or ordering. A rejected conversion
leaves the requested output file untouched.

To inspect the parsed IR using the previous structural format, run
`fermata import --format structural score.musicxml`. This dump uses a
separate S-expression grammar. Keep the original XML for any information
outside the parser's supported subset.

### As a Library

The default compiler retains its C-major fallback. To preserve undeclared
keys, pass a policy explicitly.

```rust
use fermata::{CompileOptions, KeyPolicy, compile_with_key_policy, parse};

fn main() -> Result<(), fermata::CompileError> {
    let score = parse("(score (part :piano (measure (note d4 :q))))")?;
    let xml = compile_with_key_policy(&score, CompileOptions::musicxml(), KeyPolicy::ExplicitOnly)?;
    assert!(!xml.contains("<key"));
    Ok(())
}
```

For source-to-IR compilation, use
`fermata::lang::compile_with_key_policy(source, KeyPolicy::ExplicitOnly)`.

```rust,ignore
use fermata::{parse, compile, CompileOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse Fermata source to AST
    let source = r#"
        (score :title "My Song"
          (part :piano
            (measure
              (note c4 :q)
              (note d4 :q)
              (note e4 :q)
              (note f4 :q))))
    "#;
    let score = parse(source)?;

    // Compile to MusicXML (default)
    let xml = compile(&score, CompileOptions::default())?;
    std::fs::write("output.musicxml", &xml)?;

    // Or compile to S-expression format
    let sexpr = compile(&score, CompileOptions::sexpr())?;
    println!("{}", sexpr);

    Ok(())
}
```

For lower-level control, use the modules directly:

- `fermata::lang` - Language parsing and compilation
- `fermata::musicxml` - MusicXML parsing and emission
- `fermata::sexpr` - S-expression parsing and printing
- `fermata::ir` - MusicXML-faithful intermediate representation

## Language Reference

Use `fermata show` to explore the language:

```bash
fermata show syntax        # Quick syntax overview
fermata show durations     # :w :h :q :8 :16 :32 :64
fermata show pitches       # C4, D#5, Bb3, etc.
fermata show dynamics      # pp, p, mp, mf, f, ff, etc.
fermata show articulations # staccato, accent, tenuto, etc.
fermata show clefs         # treble, bass, alto, tenor, etc.
fermata show keys          # Key signatures and modes
```

### Quick Reference

```lisp
;; Notes with pitch and duration
(note c4 :q)              ; C4 quarter note
(note d#5 :h)             ; D#5 half note
(note bb3 :8)             ; Bb3 eighth note

;; Rests
(rest :q)                 ; quarter rest
(rest :w)                 ; whole rest

;; Chords (pitches in nested list, then duration)
(chord (c4 e4 g4) :q)     ; C major triad, quarter

;; Durations
:w                        ; whole
:h                        ; half
:q                        ; quarter
:8                        ; eighth
:16                       ; sixteenth
:32                       ; thirty-second

;; Score structure
(score
  :title "Title"
  :composer "Composer"
  (part :piano                    ; or :name "Piano"
    (measure
      (time 4 4)                  ; time signature
      (clef :treble)              ; clef
      (key c :major)              ; key signature
      (note c4 :q)
      (note d4 :q)
      (note e4 :h))))

;; Dynamics
(p) (pp) (ppp)            ; piano variants
(f) (ff) (fff)            ; forte variants
(mp) (mf)                 ; mezzo variants
(sfz) (fp)                ; accents

;; Articulations (on notes)
(note c4 :q :staccato)
(note c4 :q :accent)
(note c4 :q :tenuto)

;; Barlines
(barline :final)          ; end barline
(barline :double)         ; double barline
(barline :repeat-forward) ; repeat start
(barline :repeat-backward); repeat end

;; Theory macros (planned)
(scale c :major)          ; => (c4 d4 e4 f4 g4 a4 b4 c5)
(chord-voicing c :dom7)   ; => (c4 e4 g4 bb4)
```

## Related Projects

- [verovioxide](https://github.com/music-comp/verovioxide) — Rust bindings for Verovio music engraving
- [Verovio](https://www.verovio.org/) — Fast, lightweight music notation engraving library
- [LilyPond](https://lilypond.org/) — Music engraving program for publication-quality scores

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/music-comp/fermata/blob/main/crates/fermata/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](https://github.com/music-comp/fermata/blob/main/crates/fermata/LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

---

*"Music is the space between the notes."* — Claude Debussy

[//]: ---Named-Links---

[logo]: assets/images/logo/v1-x250.png
[logo-large]: assets/images/logo/v1.png
[build]: https://github.com/music-comp/fermata/actions/workflows/cicd.yml
[build-badge]: https://github.com/music-comp/fermata/actions/workflows/cicd.yml/badge.svg
[crate]: https://crates.io/crates/fermata
[crate-badge]: https://img.shields.io/crates/v/fermata.svg
[docs]: https://docs.rs/fermata/
[docs-badge]: https://img.shields.io/badge/rust-documentation-blue.svg
[tag-badge]: https://img.shields.io/github/tag/music-comp/fermata.svg
[tag]: https://github.com/music-comp/fermata/tags
