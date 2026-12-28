# 6a-3 · Per-session history, filters and prompt synchronization

**Input** · 6a-2

**Primary record** · V0033 · `crates/design/dev/0033-phase-6a-core-repl-milestone-3-typed-history-query.md`

**Change evidence** · e369143 · [commit details](../../../artifacts/changes.md)

Implemented. The original at 77699b3 was revised by 427dcd9 and aab94c9. The commit claims 16 criteria, 4,015 tests and 93.46% overall coverage. Criterion 4 says every command, but src/repl/mod.rs lines 363–373 omit quit. Only Eval and Command are produced by the loop. Message variants, JSON support and a chat stub do not establish communication or persistence.

The [ledger](ledger.md) indexes the source checks. See the [arc](../arc-plan.md) for shared prerequisites, verification context and scope. No independent acceptance recorded.

## Assignment history

Current assignment · none. Only a historical plan survives here. Separate prompt issuance and iteration history are unknown.

Earlier wording survives in the original Git history. See the [variant inventory](../../../artifacts/sources.tsv) for exact blobs and dates. No evidence of a separately issued corrective prompt.


---

**Historical source** `crates/design/dev/0033-phase-6a-core-repl-milestone-3-typed-history-query.md` · original lines 1–749. Historical instructions and check marks carry no current authority.

# Phase 6a: Core REPL — Milestone 3: Typed History & Query

> **For:** Claude Code (Opus) with Rust-SKILL.md agents
> **Scope:** HistoryEntry, EntryKind, typed history on Session, history query/filtering, display formatting, REPL commands
> **Depends On:** Milestone 6a-2 (0032, revised)

> **Revision Note:** This document was rewritten on 2026-02-15 to reflect the actual codebase architecture established by Milestones 1.5 (0034) and 2 (0032 revised). Key changes from the original:
> - No separate `fermata-repl` crate — everything lives in `crates/fermata/src/repl/`
> - History types go in `src/repl/history.rs` (not a separate `src/history/` module tree)
> - Lisp-style history variables (`*`, `**`, `***`, `+`, `++`, `+++`) already exist and are preserved alongside indexed history
> - `push_result()` and `push_expression()` also create `HistoryEntry` records
> - Session already has an accumulated score (`ScorePartwise`) from Milestone 2
> - `serde`/`serde_json` are already in dependencies
> - Chat uses `/` prefix (not `//`) with MUD-style subcommands
> - reedline instead of rustyline
> - Prompt counter synchronization with session's `next_index`

---

## Overview

This milestone adds a fully typed, queryable history system alongside the existing Lisp-style history variables. At the end of this milestone:

- Every expression evaluation and REPL command produces a `HistoryEntry` with a monotonic index, timestamp, and typed `EntryKind`
- Lisp-style history variables (`*`, `**`, `***`, `+`, `++`, `+++`) continue to work as before
- `:history` shows recent entries
- `:history 10:20` shows a specific range
- `:history --code` filters to Eval entries only
- `:history --grep <pat>` searches within entry text
- `:history --since <dur>` filters by time
- The prompt counter synchronizes with the session's `next_index`

Two `EntryKind` variants are implemented here: **Eval** and **Command**. The remaining three (AiMessage, UserMessage, System) arrive in Milestone 4 (6b). The history infrastructure is designed to accommodate all five from the start.

---

## Architecture

### HistoryEntry

```rust
pub struct HistoryEntry {
    index: u64,                    // Monotonic, gapless, 1-based (private)
    timestamp: SystemTime,         // Wall-clock time (private)
    kind: EntryKind,               // What happened (private)
}

impl HistoryEntry {
    /// Create entry with given index. Only callable from `Session::push_history`.
    pub(super) fn new(index: u64, kind: EntryKind) -> Self {
        Self {
            index,
            timestamp: SystemTime::now(),
            kind,
        }
    }

    pub fn index(&self) -> u64 { self.index }
    pub fn timestamp(&self) -> SystemTime { self.timestamp }
    pub fn kind(&self) -> &EntryKind { &self.kind }
}
```

### EntryKind (This Milestone)

```rust
EntryKind::Eval {
    input: String,            // Raw source text
    result: Option<String>,   // Display representation of result
    error: Option<String>,    // Error message, if any
}

EntryKind::Command {
    raw: String,              // Full command text (without ':')
    output: Option<String>,   // Command output, if any
}
```

### EntryKind (Added in Milestone 4)

```rust
// Defined now as variants but not created by the REPL loop until Milestone 4.
// Defining them now avoids breaking changes.

EntryKind::AiMessage {
    content: String,
    source: String,           // "mcp", "test-inject", etc.
}

EntryKind::UserMessage {
    content: String,
}

EntryKind::System {
    event: SystemEvent,
}
```

### HistoryQuery

```rust
pub struct HistoryQuery {
    from_index: Option<u64>,          // Private fields
    to_index: Option<u64>,
    since: Option<Duration>,          // std::time::Duration
    kinds: Vec<EntryKindFilter>,
    text_search: Option<String>,
    limit: Option<usize>,
}

impl HistoryQuery {
    pub fn new() -> Self { Self::default() }

    /// Consuming builder methods (take `mut self`, return `Self`)
    pub fn range(mut self, from: Option<u64>, to: Option<u64>) -> Self {
        self.from_index = from;
        self.to_index = to;
        self
    }

    pub fn code_only(mut self) -> Self {
        self.kinds = vec![EntryKindFilter::Eval];
        self
    }

    // ... other builder methods consume self and return Self

    /// Execute query (non-consuming, for re-execution)
    pub fn execute<'a>(&self, history: &'a [HistoryEntry]) -> Vec<&'a HistoryEntry> {
        // ... query logic
    }
}
```

### Where History Lives

History is a `Vec<HistoryEntry>` on `Session` (from Milestone 2). The REPL loop creates entries and pushes them. The index comes from `session.next_index`, which is already established.

```
Session (from Milestone 2)
├── ...
├── history: Vec<HistoryEntry>     ← NEW in this milestone
├── next_index: u64                ← existing (M2), now also drives history indices
├── results: [Option<ScorePartwise>; 3]   ← existing Lisp-style *, **, ***
├── expressions: [Option<Sexpr>; 3]       ← existing Lisp-style +, ++, +++
└── ...
```

### Relationship to Lisp-Style History Variables

The Lisp-style history variables (`*`, `**`, `***`, `+`, `++`, `+++`) serve a different purpose from indexed history:

- **Lisp-style:** Quick access to the last 3 results/expressions by fixed symbols. Used in expression evaluation (e.g., typing `*` to recall the last result).
- **Indexed history:** Numbered timeline of all interactions with metadata. Used for `:history` queries and future persistence.

Both systems coexist. When `push_result()` and `push_expression()` are called, they continue to update the Lisp-style arrays. The REPL loop additionally calls `push_history()` to create a `HistoryEntry` for the indexed timeline.

### Prompt Counter Synchronization

Currently, the prompt's `AtomicUsize` counter is independent of the session's `next_index`. In this milestone, they are synchronized:

- The prompt counter is set from `session.next_index` when the session changes
- After each interaction, `session.next_index` advances (via `push_history`), and the prompt counter is updated to match
- This ensures the prompt number matches history entry indices

---

## Task 0: No New Dependencies

All required dependencies are already in `crates/fermata/Cargo.toml`:

- `serde = "1"` with `derive` feature — for `Serialize`/`Deserialize` on history types
- `serde_json = "1"` — for JSONL serialization tests and future persistence

Timestamps use `std::time::SystemTime` (no `chrono` dependency needed).

---

## Task 1: History Types (`src/repl/history.rs`)

New file within the existing `src/repl/` directory:

```rust
//! Typed history: every REPL interaction as a numbered, timestamped entry.

use std::time::SystemTime;
use serde::{Deserialize, Serialize};

/// A single history entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    index: u64,
    #[serde(with = "systemtime_serde")]
    timestamp: SystemTime,
    kind: EntryKind,
}

impl HistoryEntry {
    /// Create entry with given index. Only callable from `Session::push_history`.
    pub(super) fn new(index: u64, kind: EntryKind) -> Self {
        Self {
            index,
            timestamp: SystemTime::now(),
            kind,
        }
    }

    pub fn index(&self) -> u64 { self.index }
    pub fn timestamp(&self) -> SystemTime { self.timestamp }
    pub fn kind(&self) -> &EntryKind { &self.kind }
}

/// The type of a history entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EntryKind {
    Eval {
        input: String,
        result: Option<String>,
        error: Option<String>,
    },
    Command {
        raw: String,
        output: Option<String>,
    },
    AiMessage {
        content: String,
        source: String,
    },
    UserMessage {
        content: String,
    },
    System {
        event: SystemEvent,
    },
}

/// System events recorded in history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SystemEvent {
    SessionCreated { name: String },
    SessionSwitched { from: String, to: String },
    ReplStarted,
    ReplShutdown,
}

/// Filter for entry kinds in queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKindFilter {
    Eval,
    Command,
    AiMessage,
    UserMessage,
    System,
}
```

**Key methods on `HistoryEntry`:**

| Method | Returns | Description |
|--------|---------|-------------|
| `new(index, kind)` | `Self` | Create entry with current timestamp (`pub(super)` only) |
| `index()` | `u64` | Get the entry's index |
| `timestamp()` | `SystemTime` | Get the entry's timestamp |
| `kind()` | `&EntryKind` | Get reference to the entry kind |
| `is_eval()` | `bool` | Check if Eval variant |
| `is_command()` | `bool` | Check if Command variant |
| `text_content()` | `&str` | Searchable text (input for Eval, raw for Command) |
| `type_label()` | `&'static str` | Short label: "eval", "cmd", "ai", "user", "sys" |

**Key methods on `EntryKindFilter`:**

| Method | Returns | Description |
|--------|---------|-------------|
| `matches(entry)` | `bool` | Check if entry matches this filter |

---

## Task 2: History Query (`src/repl/query.rs`)

New file:

```rust
//! History query and filtering.

use std::time::{Duration, SystemTime};
use super::history::{EntryKindFilter, HistoryEntry};

/// A composable query over history entries.
#[derive(Debug, Clone, Default)]
pub struct HistoryQuery {
    from_index: Option<u64>,
    to_index: Option<u64>,
    since: Option<Duration>,
    kinds: Vec<EntryKindFilter>,
    text_search: Option<String>,
    limit: Option<usize>,
}

impl HistoryQuery {
    pub fn new() -> Self { Self::default() }

    // Consuming builder methods (take `mut self`, return `Self`)
    pub fn range(mut self, from: Option<u64>, to: Option<u64>) -> Self {
        self.from_index = from;
        self.to_index = to;
        self
    }

    pub fn code_only(mut self) -> Self {
        self.kinds = vec![EntryKindFilter::Eval];
        self
    }

    pub fn chat_only(mut self) -> Self {
        self.kinds = vec![EntryKindFilter::AiMessage, EntryKindFilter::UserMessage];
        self
    }

    pub fn system_only(mut self) -> Self {
        self.kinds = vec![EntryKindFilter::System];
        self
    }

    pub fn grep(mut self, pattern: String) -> Self {
        self.text_search = Some(pattern);
        self
    }

    pub fn since_duration(mut self, dur: Duration) -> Self {
        self.since = Some(dur);
        self
    }

    pub fn limit(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }

    /// Execute query on history slice (non-consuming for re-execution).
    pub fn execute<'a>(&self, history: &'a [HistoryEntry]) -> Vec<&'a HistoryEntry> {
        // ... query logic
    }
}
```

**Builder methods:**

| Method | Description |
|--------|-------------|
| `new()` | Create empty query (matches all) |
| `range(from, to)` | Set index range (inclusive), consumes self |
| `code_only()` | Filter to Eval entries, consumes self |
| `chat_only()` | Filter to AiMessage + UserMessage, consumes self |
| `system_only()` | Filter to System events, consumes self |
| `grep(pattern)` | Case-insensitive substring search, consumes self |
| `since_duration(dur)` | Time filter, consumes self |
| `limit(n)` | Maximum results (from the end), consumes self |
| `execute(&[HistoryEntry])` | Run query, return matching `&HistoryEntry` refs (non-consuming) |

**Helper functions:**

```rust
/// Error type for duration parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseDurationError {
    MissingNumber,
    InvalidNumber(String),
    UnknownSuffix(String),
    Empty,
}

impl Display for ParseDurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingNumber => write!(f, "duration must start with a number"),
            Self::InvalidNumber(s) => write!(f, "invalid number: '{}'", s),
            Self::UnknownSuffix(s) => write!(f, "unknown suffix: '{}' (use s, m, h, or d)", s),
            Self::Empty => write!(f, "duration string is empty"),
        }
    }
}

/// Parse a duration string: "10m", "1h", "30s", "2d"
pub fn parse_duration(input: &str) -> Result<Duration, ParseDurationError>;

/// Parse a range string: "10:20", "5:", ":15", "42"
pub fn parse_range(input: &str) -> (Option<u64>, Option<u64>);
```

**Query execution:**
- Filters are AND-composed: an entry must match all specified criteria
- The limit applies from the end (most recent entries)
- Empty kinds list means match all
- Text search is case-insensitive substring matching

---

## Task 3: Add History to Session (`src/repl/session.rs` Updates)

Add the history `Vec` to the `Session` struct (from Milestone 2):

```rust
pub struct Session {
    // ... existing fields from M2 ...
    /// Typed history of all interactions in this session (private).
    history: Vec<HistoryEntry>,
}
```

New methods:

```rust
impl Session {
    /// Get slice of all history entries for querying.
    pub fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    /// Push a history entry. Uses the next index automatically.
    pub fn push_history(&mut self, kind: EntryKind) -> u64 {
        let idx = self.advance_index();
        let entry = HistoryEntry::new(idx, kind);
        self.history.push(entry);
        idx
    }
}
```

**Integration with Lisp-style history:**

The REPL loop calls both systems:

```rust
// In eval_expression (mod.rs):
// 1. Compile the expression
// 2. Push to Lisp-style history (existing):
session.push_expression(sexpr);
session.push_result(score.clone());
// 3. Push to indexed history (new):
session.push_history(EntryKind::Eval {
    input: source.to_string(),
    result: Some(display_string),
    error: None,
});
```

The `push_history` call uses `advance_index()` which also drives the prompt counter. The Lisp-style `push_expression`/`push_result` calls do NOT advance the index — only `push_history` does.

---

## Task 4: History Display Formatting (`src/repl/display.rs` Updates)

Add history display functions to the existing `display.rs`:

```rust
/// Format a history entry for REPL display.
/// Uses entry.index(), entry.kind() accessor methods.
pub fn format_history_entry(entry: &HistoryEntry, use_colors: bool) -> String;

/// Format a list of history entries.
pub fn format_history_listing(entries: &[&HistoryEntry], use_colors: bool) -> String;
```

**Eval entry format:**
```
In[3]:  (score :title "Test" (part :name "Piano" (measure (note c4 :q))))
Out[3]: (score ...)
```

**Command entry format:**
```
In[5]:  :settings
        display mode:   sexpr
        dark mode:      auto
```

**Error entry format:**
```
In[7]:  (note xyz :q)
Err[7]: Invalid pitch: xyz
```

**System event format:**
```
[9] (system) Session 'bach-chorale' created
```

The listing format uses these per-entry formats joined by newlines. Empty results show `(no matching entries)`.

---

## Task 5: History REPL Command (`src/repl/commands.rs` Updates)

Add `:history` to the command dispatch:

```rust
"history" | "hist" => handle_history(args, sessions, use_colors),
```

**Argument parsing:**

```
:history              → last 20 entries (default)
:history 10:20        → entries 10 through 20
:history 42           → just entry 42
:history --code       → only Eval entries
:history --chat       → only message entries
:history --system     → only system events
:history --all        → all entries (no kind filter)
:history --grep note  → entries containing "note"
:history --since 10m  → entries from the last 10 minutes
:history 5:15 --code  → Eval entries in range 5-15
```

Flags and ranges can be combined freely. Multiple flags are AND-composed.

**Duration suffixes:**

| Suffix | Meaning |
|--------|---------|
| `s`, `sec`, `seconds` | Seconds |
| `m`, `min`, `minutes` | Minutes |
| `h`, `hr`, `hours` | Hours |
| `d`, `day`, `days` | Days |

Also add to `:help` general help text and add a `:help history` topic.

**Error handling:**

When `parse_duration` fails, display the `ParseDurationError` message to the user:

```rust
match parse_duration(arg) {
    Ok(dur) => query = query.since_duration(dur),
    Err(e) => return Err(format!("Invalid duration: {}", e)),
}
```

---

## Task 6: Update REPL Loop to Record History (`src/repl/mod.rs` Updates)

The `handle_input` method (and its callees) are updated to record history entries:

**Expression evaluation:**

```rust
fn eval_expression(&mut self, source: &str) {
    // ... existing parse/compile logic ...

    match compile(source) {
        Ok(score) => {
            let session = self.sessions.active_mut().unwrap();

            // Lisp-style history (existing)
            session.push_expression(sexpr);
            session.push_result(score.clone());

            // Format display string
            let display = format_result_for_mode(&score, session.display_mode(), ...);

            // Indexed history (new)
            session.push_history(EntryKind::Eval {
                input: source.to_string(),
                result: display.clone(),
                error: None,
            });

            // Display
            if let Some(output) = display {
                println!("{}", output);
            }
        }
        Err(e) => {
            let session = self.sessions.active_mut().unwrap();
            let error_str = format_compile_error(&e, self.use_colors);

            // Indexed history (new)
            session.push_history(EntryKind::Eval {
                input: source.to_string(),
                result: None,
                error: Some(error_str.clone()),
            });

            println!("{}", error_str);
        }
    }
}
```

**Command execution:**

```rust
fn handle_command(&mut self, cmd: &str, use_colors: bool) -> ReplResult<bool> {
    let result = commands::dispatch(cmd, &mut self.sessions, use_colors)?;

    let (output_text, should_exit) = match &result {
        CommandResult::Continue => (None, false),
        CommandResult::Exit => (None, true),
        CommandResult::Output(msg) => {
            println!("{}", msg);
            (Some(msg.clone()), false)
        }
        CommandResult::DisplayModeChanged(mode) => {
            let msg = format!("Display mode set to: {}", mode.name());
            println!("{}", format_info(&msg, use_colors));
            (Some(msg), false)
        }
        CommandResult::ShowBanner => {
            self.print_banner();
            (None, false)
        }
    };

    // Record in history (except quit)
    if !should_exit {
        if let Some(session) = self.sessions.active_mut() {
            session.push_history(EntryKind::Command {
                raw: cmd.to_string(),
                output: output_text,
            });
        }
    }

    Ok(should_exit)
}
```

**Prompt counter sync:**

After `push_history` advances `next_index`, the prompt counter is updated:

```rust
// After handling input:
if let Some(session) = self.sessions.active() {
    prompt.set_counter(session.next_index as usize);
}
```

This requires adding a `set_counter` method to `FermataPrompt`:

```rust
impl FermataPrompt {
    /// Set counter to specific value for session sync.
    pub fn set_counter(&self, value: usize) {
        self.counter.store(value, Ordering::Relaxed);
    }
}
```

---

## New/Modified File Layout

```
src/repl/
├── history.rs       ← NEW: HistoryEntry, EntryKind, SystemEvent, EntryKindFilter
├── query.rs         ← NEW: HistoryQuery, parse_duration, parse_range
├── session.rs       ← MODIFIED: add Vec<HistoryEntry>, push_history() method
├── commands.rs      ← MODIFIED: add :history command, parse_history_args()
├── display.rs       ← MODIFIED: add format_history_entry(), format_history_listing()
├── prompt.rs        ← MODIFIED: add set_counter() for sync with session.next_index
├── mod.rs           ← MODIFIED: record history in eval_expression/handle_command
├── config.rs        ← UNCHANGED
├── env.rs           ← UNCHANGED (from M2)
├── error.rs         ← UNCHANGED
├── highlighter.rs   ← UNCHANGED
├── input.rs         ← UNCHANGED
├── manager.rs       ← UNCHANGED (from M2)
├── render.rs        ← UNCHANGED [render feature]
└── validator.rs     ← UNCHANGED
```

---

## Trait Implementations

| Type | Derives / Impls |
|------|----------------|
| `HistoryEntry` | `Debug, Clone, Serialize, Deserialize` |
| `EntryKind` | `Debug, Clone, Serialize, Deserialize` + `#[serde(tag = "type")]` |
| `SystemEvent` | `Debug, Clone, Serialize, Deserialize` |
| `EntryKindFilter` | `Debug, Clone, Copy, PartialEq, Eq` |
| `HistoryQuery` | `Debug, Clone, Default` |
| `ParseDurationError` | `Debug, Clone, PartialEq, Eq` + `Display` |

**Rationale:**
- `HistoryEntry`, `EntryKind`, `SystemEvent` get `Serialize, Deserialize` for JSONL persistence.
- `EntryKindFilter` gets `Copy` (fieldless enum used in comparisons).
- `HistoryQuery` gets `Default` for empty "match all" query.
- `ParseDurationError` gets `Display` for user-facing error messages.
- All types get `Debug` for logging and test assertions.

---

## Acceptance Criteria

1. `HistoryEntry` struct with private fields accessed via `index()`, `timestamp()`, and `kind()` methods
2. `EntryKind` has all five variants (Eval, Command, AiMessage, UserMessage, System) — only Eval and Command are created by the REPL loop in this milestone
3. Every expression evaluation creates an Eval entry in the active session's history
4. Every command execution creates a Command entry in the active session's history
5. Lisp-style history variables (`*`, `**`, `***`, `+`, `++`, `+++`) continue to work alongside indexed history
6. `:history` shows the last 20 entries (default)
7. `:history 10:20` shows entries in the specified index range
8. `:history --code` shows only Eval entries
9. `:history --grep <pat>` filters by case-insensitive substring match
10. `:history --since <dur>` filters by time (supports `s`, `m`, `h`, `d` suffixes)
11. Filters compose: `:history 1:100 --code --grep chord` works
12. History indices are monotonic, gapless, and 1-based
13. The prompt counter synchronizes with the session's `next_index`
14. History entries serialize to JSON (for future persistence)
15. All unit tests and integration tests pass
16. `HistoryEntry` fields are private; entries can only be created through `Session::push_history()`

---

## Implementation Notes

1. **All five `EntryKind` variants are defined now.** Even though only Eval and Command are used in this milestone, defining all five avoids a breaking API change in Milestone 4. The AiMessage, UserMessage, and System variants are inert — the REPL loop doesn't create them yet, but tests can construct them and the display/query infrastructure handles them.

2. **`push_history` is the single entry point for indexed history.** All history writes go through `Session::push_history()`, which handles index assignment via `advance_index()`. This ensures the monotonic, gapless invariant. The REPL loop must never manually create a `HistoryEntry` with an index — always use `push_history`.

3. **Lisp-style and indexed history are complementary.** `push_expression`/`push_result` update the `[Option<T>; 3]` arrays for `*`/`+` symbols. `push_history` appends to the `Vec<HistoryEntry>` timeline. Both happen on every eval. The Lisp-style push does NOT call `advance_index` — only `push_history` does.

4. **Text search is case-insensitive substring matching.** No regex, no fuzzy search. This is intentionally simple. The `--grep` flag echoes Git's interface.

5. **The limit applies from the end.** When `--limit 20` is active (the default with no range), the query returns the _last_ 20 entries, not the first 20. This matches expected behavior: `:history` shows recent interactions.

6. **`serde` derives on history types.** These are needed for JSONL serialization (future persistence milestone) and for IPC (future MCP bridge milestone). Adding them now means the types are ready without a retrofit. `SystemTime` serialization uses a custom serde helper for portability.

7. **Prompt counter synchronization.** The `FermataPrompt`'s `AtomicUsize` counter is updated to match `session.next_index` after each interaction and when switching sessions. This means the number shown in the prompt (`𝄐 [session-name] [n] ❱`) corresponds directly to the index that the next history entry will receive.

8. **No separate `src/history/` module tree.** History types go in `src/repl/history.rs` and query types in `src/repl/query.rs` to match the flat module structure established in Milestones 1.5 and 2. All REPL infrastructure lives under `src/repl/`.

9. **Private fields on `HistoryEntry` (AP-06, TD-05, TD-17).** Fields are private with accessor methods. Constructor is `pub(super)` so only `Session::push_history()` can create entries, enforcing the monotonic index invariant. Matches `SessionMetadata` pattern from Milestone 2.

10. **Consuming builder on `HistoryQuery` (AP-11, TD-03).** All builder methods take `mut self` and return `Self`. The `execute()` method takes `&self` (non-consuming) for re-execution on different data.

11. **`execute()` accepts `&[HistoryEntry]` not `&Vec<HistoryEntry>` (AP-02).** `Session::history()` returns `&[HistoryEntry]`. This follows standard Rust idiom of accepting the most general borrow type.

12. **`parse_duration` returns `Result`, not `Option`.** Allows `:history --since` to show specific error messages. Follows Milestone 2 convention (Implementation Note 10).

13. **Session name validation.** No validation newtype needed—session names have no documented invariants. The `SessionId` slug (already a newtype) provides normalized identifiers.

---

*Previous: 0032-revised (Milestone 2 — Session Model & Manager)*
*Next: Milestone 4 (6b) — Chat Mode & Message Queue*
