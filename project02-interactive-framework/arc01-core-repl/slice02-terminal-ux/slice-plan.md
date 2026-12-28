# 6a-1.5 · Terminal interaction, rendering and display state

**Input** · 6a-1

**Primary record** · V0034 · `crates/design/dev/0034-phase-6a-core-repl-milestone-1.5-term-ux-enhancements.md`

**Change evidence** · cb785a1 9e9308e 6f3ba16 7bfb8da 41eac4f 9756e77 4e1d9d1 9e05003 a534e4d 05f8c50 6eab960 33ac880 a75ede6 313c842 · [commit details](../../../artifacts/changes.md)

Retrospective, recorded in 427dcd9. The [rendering design](artifacts/rendering.md) separates value from display. State and rotating symbols preceded display modes, optional Verovio rendering, resolution fixes, caching, dark mode, highlighting, banners and the counter. The design’s viuer, export and pagination proposals cannot all be inferred from PNG support.

The [ledger](ledger.md) indexes the source checks. See the [arc](../arc-plan.md) for shared prerequisites, verification context and scope. No independent acceptance recorded.

## Assignment history

Current assignment · none. Post-factum account. No assignment inferred.

## Supporting records

- [rendering](artifacts/rendering.md)


---

**Historical source** `crates/design/dev/0034-phase-6a-core-repl-milestone-1.5-term-ux-enhancements.md` · original lines 1–407. Historical instructions and check marks carry no current authority.

# Phase 6a: Core REPL — Milestone 1.5: Terminal UX Enhancements

> **For:** Claude Code (Opus) with Rust-SKILL.md agents
> **Scope:** Post-factum documentation of enhancements made after Milestone 1 and before Milestone 2
> **Depends On:** Milestone 6a-1 (0031)

---

## Overview

This milestone documents the terminal UX enhancements that were implemented on top of the basic REPL loop from Milestone 1. These changes were made organically during development and represent a substantial departure from the original Milestone 1 spec in architecture, library choices, and feature scope.

The key changes:

1. **Single-crate architecture** — REPL lives inside `crates/fermata/` rather than a separate `fermata-repl` crate
2. **reedline replaces rustyline** — modern line editor with built-in validation, highlighting, and history
3. **MUD-style chat commands** — `/say`, `/em`, `/me` instead of `//` prefix
4. **Custom prompt** — Musical symbol with line counter and color-aware formatting
5. **Syntax highlighting** — Rainbow parentheses and keyword coloring
6. **Lisp-style history variables** — `*`, `**`, `***` for results; `+`, `++`, `+++` for expressions
7. **Multiple display modes** — Sexpr, MusicXML, MEI, MIDI, PNG, Silent
8. **Feature-gated rendering** — Verovio-based rendering to MEI, MIDI, and PNG with terminal image display
9. **Dark mode support** — Auto-detection and manual override
10. **Configuration** — TOML-based config via confyg with custom banner support

---

## Changes from Milestone 1

### Architectural Change: Single Crate

**Original:** Separate `fermata-repl` crate with its own binary.

**Actual:** REPL lives at `crates/fermata/src/repl/` within the main `fermata` crate. The `fermata` binary defaults to REPL when no subcommand is given.

**Rationale:** Single binary, simpler dependency graph, direct access to all internal types without re-exporting. The REPL is tightly coupled to the compiler, IR types, and S-expression printer — a separate crate would require extensive public API surface on `fermata`.

### Library Change: reedline Replaces rustyline

**Original:** `rustyline = "14"` with `DefaultEditor`, manual multi-line buffer, manual paren_depth tracking.

**Actual:** `reedline = "0.45"` + `nu-ansi-term = "0.50"`.

**Benefits:**

- Built-in `Validator` trait — multi-line detection moved from manual buffer management to `FermataValidator`
- Built-in `Highlighter` trait — syntax coloring integrated directly
- `FileBackedHistory` — persistent history without manual file I/O
- Composable middleware architecture (validator, highlighter, history as separate components)

**Impact:** The `Repl` struct no longer needs `input_buffer: String` or `paren_depth: i32` fields. reedline handles multi-line accumulation internally when the validator returns `Incomplete`.

### Input Classification Change: Chat Commands

**Original:** `//` prefix for chat, yielding `InputClassification::Chat(String)`.

**Actual:** `/` prefix with MUD-style subcommands.

**Chat classification:**

- `/message` → `ChatKind::Say("message")`
- `/say message` → `ChatKind::Say("message")`
- `/em action` → `ChatKind::Emote("action")`
- `/me action` → `ChatKind::Emote("action")`

**Types:**

```rust
pub enum InputKind {
    Expression(String),
    Command(String),
    Chat(ChatKind),
    Empty,
}

pub enum ChatKind {
    Say(String),
    Emote(String),
}
```

Note: `InputClassification` was renamed to `InputKind`, and `paren_depth()` was replaced by `needs_continuation()` which returns `bool` rather than a depth count.

### New Module: prompt.rs

**File:** `src/repl/prompt.rs`

`FermataPrompt` implements reedline's `Prompt` trait with:

- Musical symbol prefix: `𝄐`
- Atomic line counter in brackets: `[n]`
- Colored bracket indicator: `❱`
- Full prompt format: ` 𝄐 [n] ❱ ` (with ANSI colors when enabled)
- Continuation prompt: `───▷`
- History search indicator with passing/failing status

The counter uses `AtomicUsize` and is incremented externally by the REPL loop after each complete input (not on every render, which would cause double-counting since reedline renders prompts multiple times).

### New Module: highlighter.rs

**File:** `src/repl/highlighter.rs`

`FermataHighlighter` implements reedline's `Highlighter` trait with:

- **Rainbow parentheses** — 6-color cycle (Red, Yellow, Green, Cyan, Blue, Magenta) based on nesting depth
- **Keyword highlighting** — Blue bold for form names (`score`, `part`, `measure`, `note`, `rest`, `chord`, dynamics, etc.)
- **Keyword arguments** — Cyan for `:` prefixed keywords (`:q`, `:title`, etc.)
- **String literals** — Green for quoted strings, including escape handling
- **Numbers** — Magenta for numeric literals
- **Notes** — Yellow for pitch notation (e.g., `c4`, `d#5`, `bb3`)
- **Comments** — Dark gray italic for `;` line comments
- Graceful no-op when colors are disabled

### New Module: validator.rs

**File:** `src/repl/validator.rs`

`FermataValidator` implements reedline's `Validator` trait. Delegates to `needs_continuation()` from `input.rs`, which checks for unbalanced parentheses (respecting string literals and escape sequences).

This replaces the manual `paren_depth: i32` field and `input_buffer: String` accumulator from the original Milestone 1 `Repl` struct. reedline handles the multi-line buffer internally when the validator returns `Incomplete`.

### New Module: config.rs

**File:** `src/repl/config.rs`

`ReplConfig` loaded via confyg (TOML-based configuration):

- Search paths: standard confyg locations
- Environment variable overrides with `FERMATA_` prefix
- `banner_file: Option<String>` — custom banner file path
- Embedded default banner via `include_str!`
- Falls back gracefully when no config file exists

### New Module: session.rs

**File:** `src/repl/session.rs`

`ReplSession` manages per-session state:

```rust
pub struct ReplSession {
    display_mode: DisplayMode,
    render_options: RenderOptions,
    dark_mode: Option<bool>,
    results: [Option<ScorePartwise>; 3],      // *, **, ***
    expressions: [Option<Sexpr>; 3],           // +, ++, +++
    warned_terminal_support: bool,
}
```

**Lisp-style history variables:**

- `*`, `**`, `***` — last 3 evaluated results stored as `ScorePartwise` (IR)
- `+`, `++`, `+++` — last 3 input expressions stored as `Sexpr` (AST)
- Rotation: new value becomes `*`, old `*` becomes `**`, old `**` becomes `***`

**DisplayMode enum:**

- `Sexpr` (default) — S-expression structural view
- `MusicXml` — XML interchange format
- `Mei` — Music Encoding Initiative (requires `render` feature)
- `Midi` — MIDI output as base64 (requires `render` feature)
- `Png` — Rendered notation image in terminal (requires `render` feature)
- `Silent` — No automatic display

**RenderOptions:**

- `width: u32` (default: 800)
- `page: u32` (default: 1, 1-indexed)
- `show_page_info: bool` (default: true)
- `dark_mode: Option<bool>` (None = auto-detect)

**HistoryValue enum:**

- `Result(Box<ScorePartwise>)` — evaluated score
- `Expression(Sexpr)` — parsed input expression

### New Module: render.rs (Feature-Gated)

**File:** `src/repl/render.rs` (only compiled with `render` feature)

**Terminal capability detection:**

```rust
pub enum TerminalSupport {
    Kitty,       // Kitty graphics protocol (best quality)
    Iterm2,      // iTerm2 inline images (also WezTerm)
    Sixel,       // Sixel graphics
    BlockChars,  // Unicode quarter blocks (works everywhere with 24-bit color)
    None,        // No image support
}
```

Detection checks `KITTY_WINDOW_ID`, `TERM_PROGRAM`, and `TERM` environment variables.

**Verovio integration:**

- Global cached `Toolkit` behind a `Mutex` for thread-safe access
- `format_as_mei()` — render score to MEI via verovio
- `format_as_midi()` — render score to MIDI (base64)
- `display_as_png()` — render score to PNG and display in terminal

**PNG display pipeline:**

1. Emit MusicXML from `ScorePartwise`
2. Load into verovio toolkit with configured options
3. Render to PNG bytes (2x scale for quality)
4. Detect terminal protocol support
5. Display via appropriate protocol (iTerm2, Kitty, Sixel, or block characters)

**Dark mode support:**

- Auto-detection via `COLORFGBG`, `TERM`, and macOS `defaults read`
- Manual override via `:set dark-mode on|off|auto`
- Color inversion of PNG for dark terminals (RGB inversion preserving alpha)

**Quarter-block character rendering:**

- Each terminal character represents a 2x2 pixel grid
- 16 quarter-block Unicode characters for all patterns
- k-means-style color clustering per cell (find best 2 colors)
- 24-bit ANSI color escapes
- Lanczos3 downscaling for sharp results

**Dependencies (feature-gated):**

- `verovioxide` — Rust bindings for Verovio engraving library
- `image` — PNG decoding/encoding, color manipulation
- `base64` — encoding for iTerm2/Kitty protocols
- `crossterm` — terminal size detection

### Enhanced Commands

**File:** `src/repl/commands.rs`

Commands now take `(&str, &mut ReplSession, bool)` signature (command text, session state, color flag).

**New commands beyond Milestone 1:**

- `:set display <mode>` — change display mode (sexpr, musicxml, mei, midi, png, silent)
- `:set dark-mode <on|off|auto>` — dark mode control
- `:settings` — view current session settings
- `:clear` / `:cls` — clear terminal screen (ANSI escape)
- `:banner` — re-display the startup banner

**Help system:**

- `:help` — general help with usage, commands, history variables, help topics, examples
- `:help commands` — detailed command reference with display modes and future commands
- `:help expressions` — Fermata expression syntax guide (forms, pitches, durations)
- `:help chat` — chat message syntax with MUD-style commands

**CommandResult enum:**

```rust
pub enum CommandResult {
    Continue,
    Exit,
    Output(String),
    DisplayModeChanged(DisplayMode),
    ShowBanner,
}
```

### Enhanced Error Handling

**File:** `src/repl/error.rs`

```rust
pub enum ReplError {
    Reedline(String),          // was: Readline(ReadlineError)
    Compile(CompileError),
    Io(std::io::Error),
    Render(String),            // NEW: rendering errors
    Message(String),
}
```

- `Reedline(String)` replaces `Readline(ReadlineError)` — reedline errors are captured as strings rather than wrapping the library's error type
- `Render(String)` added for verovio/image/terminal display errors

### Enhanced Display

**File:** `src/repl/display.rs`

- `format_result_for_mode()` — dispatch to appropriate formatter based on `DisplayMode`
- Two conditional implementations: with and without `render` feature
- `format_as_sexpr()` — green-colored S-expression output
- `format_as_musicxml()` — cyan-colored XML output
- `format_eval_result()` — legacy alias for sexpr format
- `format_compile_error()` — red "Error:" prefix
- `format_info()` — cyan informational messages
- `format_warning()` — yellow "Warning:" prefix
- `format_banner()` — styled banner with version number
- `format_chat_stub()` — dimmed chat acknowledgment

---

## Module Tree (As-Built)

```
crates/fermata/src/repl/
├── mod.rs           # Repl struct, run() loop, eval_expression, handle_input
├── commands.rs      # dispatch(), :help/:set/:settings/:clear/:banner, help topics
├── config.rs        # ReplConfig (confyg/TOML), banner file support
├── display.rs       # format_result_for_mode(), format_banner(), format_*() helpers
├── error.rs         # ReplError (Reedline, Compile, Io, Render, Message), ReplResult
├── highlighter.rs   # FermataHighlighter (rainbow parens, keyword/note/string coloring)
├── input.rs         # InputKind, ChatKind, classify(), needs_continuation()
├── prompt.rs        # FermataPrompt (𝄐 [n] ❱, AtomicUsize counter, continuation)
├── render.rs        # [render feature] TerminalSupport, verovio pipeline, PNG display
├── session.rs       # ReplSession, DisplayMode, RenderOptions, HistoryValue, history vars
└── validator.rs     # FermataValidator (reedline Validator via needs_continuation)
```

**11 files** (10 always compiled + 1 feature-gated).

---

## Dependencies (As-Built)

From `crates/fermata/Cargo.toml`:

| Dependency | Version | Purpose |
|---|---|---|
| `reedline` | 0.45 | Line editor (replaces rustyline) |
| `nu-ansi-term` | 0.50 | ANSI styling for prompt |
| `owo-colors` | 4 | Colored output in display/commands |
| `dirs` | 6 | History file path (`data_dir`) |
| `confyg` | 0.3 | TOML configuration loading |
| `log` | 0.4 | Debug logging for render timings |
| `thiserror` | 2 | Error type derives |
| `serde` | 1 | Config deserialization |
| `verovioxide` | 0.3 | [render] Verovio engraving |
| `image` | 0.25 | [render] PNG processing |
| `base64` | 0.22 | [render] Terminal protocol encoding |
| `crossterm` | 0.29 | [render] Terminal size detection |

---

## Repl Struct (As-Built)

```rust
pub struct Repl {
    editor: Reedline,
    use_colors: bool,
    session: ReplSession,
    config: ReplConfig,
}
```

Notable differences from Milestone 1's `Repl`:

- `editor: Reedline` instead of `editor: DefaultEditor`
- No `input_buffer: String` (reedline handles this)
- No `paren_depth: i32` (validator handles this)
- `session: ReplSession` for display mode, history variables, render options
- `config: ReplConfig` for TOML-based configuration
- `use_colors: bool` passed through to all formatting functions

---

## Acceptance Criteria (As-Built)

These criteria describe what IS true of the current implementation:

1. REPL lives in `crates/fermata/src/repl/` within the `fermata` crate
2. `fermata` binary defaults to REPL when no subcommand is given
3. reedline provides line editing, Ctrl-R history search, file-backed history
4. Multi-line input works via `FermataValidator` (unbalanced parens trigger continuation)
5. Syntax highlighting: rainbow parens, keywords, notes, strings, numbers, comments
6. Chat input uses `/` prefix with MUD-style subcommands (`/say`, `/em`, `/me`)
7. Prompt displays `𝄐 [n] ❱` with incrementing line counter and color support
8. Continuation prompt displays `───▷`
9. Display modes: `:set display <sexpr|musicxml|mei|midi|png|silent>`
10. Lisp-style history: `*`, `**`, `***` (results) and `+`, `++`, `+++` (expressions)
11. History values accessible as bare symbols in expression context
12. `:settings` shows current display mode, dark mode, render options
13. `:clear` clears terminal, `:banner` re-shows startup banner
14. Help system with topics: `:help commands`, `:help expressions`, `:help chat`
15. `ReplConfig` loaded from TOML with confyg, supports custom banner files
16. [render feature] Verovio rendering to MEI, MIDI, PNG
17. [render feature] Terminal image display via Kitty, iTerm2, Sixel, or block characters
18. [render feature] Dark mode auto-detection and manual override
19. All unit tests pass in each module
20. No separate `fermata-repl` crate exists

---

## Implementation Notes

1. **Score type is `ScorePartwise` (IR), not `FermataScore` (AST).** The session stores compiled results as `ScorePartwise` because that's what the compiler produces. There is no `ir_to_fermata_score()` conversion — the IR is the canonical representation. Display modes format the IR directly.

2. **No session identity or management yet.** `ReplSession` holds display state and history variables but has no name, ID, or metadata. There is a single implicit session. Session identity and management are deferred to Milestone 2.

3. **History variables are fixed-size arrays.** Results and expressions are stored in `[Option<T>; 3]` arrays with rotation. This is simpler and more efficient than a `Vec` for the fixed 3-deep history. It does not replace the need for indexed typed history (Milestone 3) — it serves a different purpose (quick reference to recent values).

4. **The `compile()` function produces `ScorePartwise` directly.** The REPL calls `compile(source)` from `crate::lang::compiler`, which returns `CompileResult<ScorePartwise>`. Sub-expression compilation (bare notes, measures) is not yet supported — users must wrap input in a `(score ...)` form.

5. **Color support is pervasive.** A `use_colors: bool` flag threads through all formatting functions. When false, no ANSI escape codes are emitted. This supports piped output and `NO_COLOR` environments.

6. **Render feature is additive.** The `render` feature gates `render.rs` compilation and switches `display.rs` between placeholder and real rendering implementations via `#[cfg(feature = "render")]` on `format_result_for_mode()`. Without the feature, MEI/MIDI/PNG display modes show a message directing users to use sexpr mode.

---

_Depends on: 0031 (Milestone 1)_
_Next: 0032-revised (Milestone 2 — Session Model & Manager)_
