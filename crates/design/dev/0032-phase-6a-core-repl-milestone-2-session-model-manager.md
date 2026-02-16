# Phase 6a: Core REPL — Milestone 2: Session Model & Manager

> **For:** Claude Code (Opus) with Rust-SKILL.md agents
> **Scope:** Session struct, SessionManager, Environment, score accumulation, session REPL commands, prompt update
> **Depends On:** Milestone 6a-1.5 (0034)

> **Revision Note:** This document was rewritten on 2026-02-15 to reflect the actual codebase architecture established by Milestone 1.5 (0034). Key changes from the original:
> - No separate `fermata-repl` crate — everything lives in `crates/fermata/src/repl/`
> - `ReplSession` already exists with display mode, render options, and Lisp-style history variables
> - Score type is `ScorePartwise` (IR), not `FermataScore` (AST)
> - No `eval.rs` module — evaluation stays in `repl/mod.rs`
> - reedline instead of rustyline, `InputKind` instead of `InputClassification`
> - Chat uses `/` prefix with MUD-style subcommands, not `//`

---

## Overview

This milestone introduces the **Session** as the fundamental unit of work, wrapping the existing `ReplSession` with identity and score accumulation. At the end of this milestone, a user can:

- Create named sessions (`:session new <name>`)
- List all sessions (`:session list`)
- Switch between sessions (`:session switch <id>`)
- View session details (`:session info`)
- Evaluate Fermata expressions that accumulate into the session's score
- See a prompt that reflects the active session name and next history index

Each session owns its own score, environment, display settings, and Lisp-style history variables. The session model established here is the scaffold that all subsequent milestones build on.

---

## Architecture

### Data Model

```
SessionManager
├── sessions: HashMap<SessionId, Session>
├── active: Option<SessionId>
└── next_session_num: u64

Session
├── id: SessionId
├── metadata: SessionMetadata
├── score: ScorePartwise              ← accumulated from evals (IR type)
├── env: Environment                  ← implicit state (current_part wired, others placeholder)
├── next_index: u64                   ← monotonic counter for history (used in prompt)
├── display_mode: DisplayMode         ← from existing ReplSession
├── render_options: RenderOptions     ← from existing ReplSession
├── dark_mode: Option<bool>           ← from existing ReplSession
├── results: [Option<ScorePartwise>; 3]  ← *, **, *** (from existing ReplSession)
├── expressions: [Option<Sexpr>; 3]      ← +, ++, +++ (from existing ReplSession)
└── warned_terminal_support: bool        ← from existing ReplSession
```

### Relationship to Existing ReplSession

The current `ReplSession` (from Milestone 1.5) manages display mode, render options, dark mode, and Lisp-style history variables. In this milestone, `Session` absorbs all of `ReplSession`'s fields and adds identity (`SessionId`, `SessionMetadata`), an accumulated score (`ScorePartwise`), an environment (`Environment`), and a history index counter.

The `ReplSession` type is removed. Its fields become part of `Session` directly.

### Score Accumulation Model

**Decision: Append-only.**

When the user evaluates a Fermata expression that produces musical content, the result is merged into the session's score:

- If the expression is a complete `(score ...)`, it **replaces** the session's score entirely.
- If the expression is a `(part ...)`, it is **appended** as a new part to the current score.
- If the expression is a `(measure ...)`, it is **appended** to the environment's current part.
- If the expression is a note, rest, chord, etc., it is **appended** to the current measure of the current part.
- If no part or measure context exists, one is created implicitly.

**Note:** In the initial implementation, only complete `(score ...)` expressions are supported. The `compile()` function produces `ScorePartwise` from a full score form. Sub-expression compilation is future work. Score accumulation logic lives in session methods rather than a separate `eval.rs` module.

### Environment Defaults

The environment tracks implicit state so that shorthand expressions work:

| Default | Type | Initial Value | Wired Up? |
|---|---|---|---|
| `current_part` | `usize` (index) | 0 | Yes — used for score accumulation |
| `current_measure` | `Option<usize>` | None | Placeholder (None = append new) |
| `current_voice` | `Option<String>` | None | Placeholder |
| `current_key` | `Option<KeyState>` | None | Placeholder |
| `current_time` | `Option<TimeState>` | None | Placeholder |
| `current_clef` | `Option<ClefState>` | None | Placeholder |
| `current_tempo` | `Option<u32>` | None | Placeholder |

The `current_part` field is used by the score accumulation logic to determine where bare measures and notes are appended. The remaining fields are infrastructure for future milestones.

---

## Task 0: No New External Dependencies

No new crate-level dependencies are needed. The existing `fermata` crate already has everything required:
- `serde` for potential future serialization of session metadata
- `reedline` for the editor
- All IR types (`ScorePartwise`, etc.) are internal

However, we do need to decide on session ID generation. Rather than adding `uuid` and `chrono` as dependencies, we use:
- **Session IDs:** Slugified user-supplied names or auto-numbered (`session-1`, `session-2`, etc.)
- **Timestamps:** `std::time::SystemTime` for created/modified metadata (avoids `chrono` dependency)

---

## Task 1: Session Types (Modify `src/repl/session.rs`)

The existing `session.rs` is refactored. `ReplSession` becomes `Session` with added identity and score:

```rust
/// A unique session identifier (slug string).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SessionId(String);

/// Session metadata.
#[derive(Debug, Clone)]
pub struct SessionMetadata {
    pub name: String,
    pub created: std::time::SystemTime,
    pub modified: std::time::SystemTime,
}

/// A single REPL session.
///
/// Contains the accumulated score, evaluation environment, display settings,
/// and Lisp-style history variables.
pub struct Session {
    pub id: SessionId,
    pub metadata: SessionMetadata,
    /// The accumulated musical score (IR type).
    score: ScorePartwise,
    /// Evaluation environment (bindings, defaults).
    env: Environment,
    /// Next monotonic history index. Used in the prompt.
    next_index: u64,
    // --- Fields absorbed from ReplSession ---
    display_mode: DisplayMode,
    render_options: RenderOptions,
    dark_mode: Option<bool>,
    results: [Option<ScorePartwise>; 3],
    expressions: [Option<Sexpr>; 3],
    warned_terminal_support: bool,
}
```

The `Session` type provides all the public methods that `ReplSession` currently has (getters/setters for display mode, render options, dark mode, history push/get), plus new methods:

```rust
impl Session {
    pub fn new(id: SessionId, name: impl Into<String>) -> Self;
    pub fn advance_index(&mut self) -> u64;
    pub fn score(&self) -> &ScorePartwise;
    pub fn score_mut(&mut self) -> &mut ScorePartwise;
    pub fn env(&self) -> &Environment;
    pub fn env_mut(&mut self) -> &mut Environment;
    pub fn summary(&self) -> SessionSummary;
    // ... all existing ReplSession methods unchanged ...
}
```

**Migration:** All code that references `ReplSession` is updated to use `Session`. The `Repl` struct changes from `session: ReplSession` to holding a `SessionManager`. All existing display mode, history variable, and render option functionality is preserved per-session.

---

## Task 2: Environment (`src/repl/env.rs`)

New file with the `Environment` struct:

```rust
/// The evaluation environment for a session.
#[derive(Debug, Clone)]
pub struct Environment {
    /// Index of the current default part (0-based).
    pub current_part: usize,
    /// Index of the current default measure within the current part.
    /// `None` means "append a new measure."
    pub current_measure: Option<usize>,
    /// Current default voice.
    pub current_voice: Option<String>,
    // Implicit musical state (placeholder — not yet acted upon):
    pub current_key: Option<KeyState>,
    pub current_time: Option<TimeState>,
    pub current_clef: Option<ClefState>,
    pub current_tempo: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct KeyState { pub fifths: i8, pub mode: String }

#[derive(Debug, Clone)]
pub struct TimeState { pub beats: u32, pub beat_type: u32 }

#[derive(Debug, Clone)]
pub struct ClefState { pub sign: String, pub line: u32 }
```

`current_part` defaults to 0 and is used by the score accumulation logic. All other fields are placeholders that default to `None`.

---

## Task 3: Session Manager (`src/repl/manager.rs`)

New file:

```rust
/// Manages all sessions and tracks the active one.
pub struct SessionManager {
    sessions: HashMap<SessionId, Session>,
    active: Option<SessionId>,
    next_session_num: u64,
}
```

**Key methods:**

| Method | Signature | Description |
|---|---|---|
| `new()` | `-> Self` | Empty manager, no sessions |
| `with_default_session()` | `-> Self` | Creates `session-1` as active |
| `create()` | `(name: Option<&str>) -> SessionId` | Create session, make active |
| `switch()` | `(id: &str) -> Result<(), String>` | Switch active session |
| `active()` | `-> Option<&Session>` | Current session ref |
| `active_mut()` | `-> Option<&mut Session>` | Current session mut ref |
| `get()` | `(id: &str) -> Option<&Session>` | Look up by ID |
| `list()` | `-> Vec<SessionSummary>` | All sessions sorted by creation |
| `active_id()` | `-> Option<&SessionId>` | Active session's ID |
| `count()` | `-> usize` | Number of sessions |

**Session ID generation:**
- User-supplied names are slugified: `"Bach Chorale"` → `"bach-chorale"`
- Auto-generated: `"session-1"`, `"session-2"`, etc.
- Uniqueness enforced: `"test"` → `"test"`, second `"test"` → `"test-2"`

**Default on startup:** `SessionManager::default()` calls `with_default_session()` which creates a `session-1` session automatically. The user always has an active session without needing to run `:session new`.

---

## Task 4: Update Repl Struct (`src/repl/mod.rs`)

The `Repl` struct changes:

```rust
pub struct Repl {
    editor: Reedline,
    use_colors: bool,
    sessions: SessionManager,     // was: session: ReplSession
    config: ReplConfig,
}
```

**Evaluation flow changes:**

```rust
fn eval_expression(&mut self, source: &str) {
    // Parse, compile, push history variables, display — same logic as before
    // BUT operate on self.sessions.active_mut() instead of self.session

    let session = self.sessions.active_mut().unwrap();
    // ... parse, check history symbols, compile ...
    // On success: update session.score, push_expression, push_result
    // Display via format_result_for_mode using session's display_mode/render_options
}
```

**Command dispatch signature changes:**

```rust
// Before (Milestone 1.5):
pub fn dispatch(cmd: &str, session: &mut ReplSession, use_colors: bool) -> ReplResult<CommandResult>

// After (Milestone 2):
pub fn dispatch(cmd: &str, sessions: &mut SessionManager, use_colors: bool) -> ReplResult<CommandResult>
```

Commands that need session state (`:set`, `:settings`) access `sessions.active_mut()`. New `:session` commands operate on the manager directly.

---

## Task 5: Update Prompt (`src/repl/prompt.rs`)

`FermataPrompt` is updated to accept an optional session name:

```rust
pub struct FermataPrompt {
    counter: AtomicUsize,
    use_colors: bool,
    session_name: Arc<Mutex<String>>,  // NEW: updated by Repl when session changes
}
```

**Prompt format changes:**

| Before (M1.5) | After (M2) |
|---|---|
| ` 𝄐 [n] ❱ ` | ` 𝄐 [session-name] [n] ❱ ` |

When the session name is empty or the default auto-name, it may be omitted to avoid clutter. The session name is synchronized via a shared `Arc<Mutex<String>>` that the `Repl` updates when switching sessions.

---

## Task 6: Session Commands (`src/repl/commands.rs`)

Add `:session` command family to the existing dispatch:

```rust
"session" | "s" => handle_session(args, sessions, use_colors),
```

**Subcommands:**

| Command | Description |
|---|---|
| `:session new [name]` | Create a new session (becomes active) |
| `:session list` / `:session ls` | List all sessions (`*` marks active) |
| `:session switch <id>` | Switch to a different session |
| `:session info` / `:session i` | Show active session details |

**`:session list` output format:**
```
 * session-1 — Session 1 (0 parts, 0 measures)
   bach-chorale — Bach Chorale (2 parts, 16 measures)
```

**`:session info` output format:**
```
Session: bach-chorale
Name:    Bach Chorale
Created: 2026-02-15 14:30
Parts:   2
Index:   42
Display: sexpr
Dark:    auto
```

---

## New/Modified File Layout

```
src/repl/
├── session.rs       ← MODIFIED: Session struct (absorbs ReplSession), SessionId, SessionMetadata
├── manager.rs       ← NEW: SessionManager, session CRUD, active session tracking
├── env.rs           ← NEW: Environment (current_part wired, others placeholder)
├── commands.rs      ← MODIFIED: add :session commands, dispatch takes SessionManager
├── prompt.rs        ← MODIFIED: accept session name, show in prompt
├── mod.rs           ← MODIFIED: Repl holds SessionManager, eval updates active session's score
├── config.rs        ← UNCHANGED
├── display.rs       ← UNCHANGED (may add session summary formatting)
├── error.rs         ← UNCHANGED
├── highlighter.rs   ← UNCHANGED
├── input.rs         ← UNCHANGED
├── render.rs        ← UNCHANGED [render feature]
└── validator.rs     ← UNCHANGED
```

---

## Acceptance Criteria

1. `SessionManager` creates, lists, switches, and queries sessions
2. Each session owns an independent score (`ScorePartwise`), environment, display mode, render options, dark mode setting, and Lisp-style history variables
3. `:session new <name>` creates a named session and makes it active
4. `:session list` shows all sessions with `*` marking the active one
5. `:session switch <id>` switches the active session; all state is preserved
6. `:session info` displays session metadata, part count, and current index
7. The prompt displays `𝄐 [session-name] [n] ❱` with live session name and index
8. Evaluating a complete `(score ...)` expression updates the active session's score
9. The history index advances on each expression (including errors)
10. Session slugs are generated from names (lowercase, hyphenated, unique)
11. `Environment` holds `current_part` (wired) and placeholder fields for future use
12. All existing display modes, Lisp-style history variables, dark mode, and render options continue to work per-session
13. Switching sessions restores all per-session state (display mode, history variables, score, etc.)
14. A default session is created on startup
15. All unit tests and integration tests pass

---

## Implementation Notes

1. **Score accumulation is whole-score only in this milestone.** The `compile()` function compiles the full input via `crate::lang::compiler::compile()`, which expects a `(score ...)` form and returns `CompileResult<ScorePartwise>`. Partial expression handling (bare notes, measures) requires changes to the compiler's top-level dispatch, which is deferred.

2. **No `ir_to_fermata_score` conversion.** Unlike the original design, the session stores `ScorePartwise` (the IR) directly. This is what the compiler produces and what the display functions consume. There is no `FermataScore` (AST) type involved in session state.

3. **No separate `eval.rs` module.** Evaluation logic remains in `repl/mod.rs` where it already lives (`eval_expression` method on `Repl`). The score accumulation step is added to this method. A separate module would add indirection without benefit since the eval logic is tightly coupled to the REPL loop (prompt output, error display, history variable management).

4. **Session ID is a slug, not a UUID.** The `SessionId` is the slug (e.g., `bach-chorale`). No UUID or chrono dependencies are needed. Timestamps use `std::time::SystemTime` for simplicity.

5. **`dispatch` signature changes.** The command dispatch function changes from `(&str, &mut ReplSession, bool)` to `(&str, &mut SessionManager, bool)`. This requires updating the calling code in `Repl::handle_command`. Commands that need session state access it via `sessions.active_mut()`.

6. **`ReplSession` is absorbed, not wrapped.** Rather than having `Session` contain a `ReplSession`, the fields are moved directly into `Session`. This avoids double indirection and keeps the API surface clean.

7. **Prompt synchronization.** The prompt needs to show the session name, but reedline's `Prompt` trait requires `&self` methods. The session name is shared via `Arc<Mutex<String>>` that both `Repl` and `FermataPrompt` reference. When the active session changes, `Repl` updates the shared string.

---

*Previous: 0034 (Milestone 1.5 — Terminal UX Enhancements)*
*Next: 0033-revised (Milestone 3 — Typed History & Query)*
