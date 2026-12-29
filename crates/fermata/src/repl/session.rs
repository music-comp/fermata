//! REPL session state management.
//!
//! This module defines the core session types for the Fermata REPL:
//!
//! - [`SessionId`] -- A unique session identifier (slug string)
//! - [`SessionMetadata`] -- Session name and timestamps
//! - [`Session`] -- The fundamental unit of work, owning a score, environment,
//!   display settings, and Lisp-style history variables
//! - [`SessionSummary`] -- A lightweight summary view for listing sessions

use std::fmt;
use std::time::SystemTime;

use crate::ir::part::PartList;
use crate::ir::score::ScorePartwise;
use crate::sexpr::Sexpr;

use super::env::Environment;
use super::history::{EntryKind, HistoryEntry};

// ---------------------------------------------------------------------------
// SessionId
// ---------------------------------------------------------------------------

/// A unique session identifier (slug string).
///
/// Session IDs are slugified strings derived from user-supplied names
/// (e.g., `"Bach Chorale"` becomes `"bach-chorale"`) or auto-generated
/// (e.g., `"session-1"`).
///
/// The inner string is immutable after construction and is accessed
/// via [`std::fmt::Display`] or [`AsRef<str>`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SessionId(String);

impl SessionId {
    /// Create a new session ID from a slug string.
    ///
    /// The caller is responsible for ensuring the string is already
    /// a valid slug (lowercase, hyphen-separated). Use
    /// [`SessionManager::create`](super::manager::SessionManager::create)
    /// for automatic slugification and uniqueness enforcement.
    pub fn new(slug: impl Into<String>) -> Self {
        Self(slug.into())
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for SessionId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

// ---------------------------------------------------------------------------
// SessionMetadata
// ---------------------------------------------------------------------------

/// Session metadata.
///
/// Tracks the human-readable name and timestamps for a session.
/// The `created` timestamp is immutable after construction; only
/// `modified` can be updated via [`touch`](SessionMetadata::touch).
#[derive(Debug, Clone)]
pub struct SessionMetadata {
    /// Human-readable session name (e.g., "Bach Chorale").
    name: String,
    /// When the session was created.
    created: SystemTime,
    /// When the session was last modified.
    modified: SystemTime,
}

impl SessionMetadata {
    /// Create new metadata with the given name.
    ///
    /// Both `created` and `modified` are set to the current time.
    pub fn new(name: impl Into<String>) -> Self {
        let now = SystemTime::now();
        Self {
            name: name.into(),
            created: now,
            modified: now,
        }
    }

    /// Get the session name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the creation timestamp.
    pub fn created(&self) -> SystemTime {
        self.created
    }

    /// Get the last-modified timestamp.
    pub fn modified(&self) -> SystemTime {
        self.modified
    }

    /// Update the modified timestamp to now.
    pub fn touch(&mut self) {
        self.modified = SystemTime::now();
    }
}

// ---------------------------------------------------------------------------
// SessionSummary
// ---------------------------------------------------------------------------

/// A summary view of a session.
///
/// Returned by [`Session::summary`] and
/// [`SessionManager::list`](super::manager::SessionManager::list).
/// Contains just enough information for display in `:session list` output.
#[derive(Debug, Clone)]
pub struct SessionSummary {
    /// The session ID (slug).
    pub id: SessionId,
    /// The human-readable session name.
    pub name: String,
    /// Number of parts in the session's score.
    pub part_count: usize,
    /// Total number of measures across all parts.
    pub measure_count: usize,
    /// Whether this session is the currently active one.
    pub is_active: bool,
}

// ---------------------------------------------------------------------------
// DisplayMode
// ---------------------------------------------------------------------------

/// Display mode for REPL output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DisplayMode {
    /// S-expression representation (structural, debugging) - default
    #[default]
    Sexpr,
    /// MusicXML output (interchange format)
    MusicXml,
    /// MEI (Music Encoding Initiative) output - requires `render` feature
    Mei,
    /// MIDI output (base64-encoded) - requires `render` feature
    Midi,
    /// Rendered PNG in terminal (via viuer) - requires `render` feature
    Png,
    /// No automatic display (value stored for later use)
    Silent,
}

impl DisplayMode {
    /// Parse a display mode from a string.
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "sexpr" | "sexp" | "s" => Some(Self::Sexpr),
            "musicxml" | "xml" | "x" => Some(Self::MusicXml),
            "mei" | "m" => Some(Self::Mei),
            "midi" | "mid" => Some(Self::Midi),
            "png" | "p" | "render" | "r" => Some(Self::Png),
            "silent" | "quiet" | "q" => Some(Self::Silent),
            _ => None,
        }
    }

    /// Get the display name for this mode.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Sexpr => "sexpr",
            Self::MusicXml => "musicxml",
            Self::Mei => "mei",
            Self::Midi => "midi",
            Self::Png => "png",
            Self::Silent => "silent",
        }
    }
}

// ---------------------------------------------------------------------------
// RenderOptions
// ---------------------------------------------------------------------------

/// Options for rendering scores to images.
#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Width in pixels (default: 800)
    pub width: u32,
    /// Page to render (1-indexed, default: 1)
    pub page: u32,
    /// Whether to show page number for multi-page scores
    pub show_page_info: bool,
    /// Dark mode override: None = auto-detect, Some(true/false) = manual
    pub dark_mode: Option<bool>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            width: 800,
            page: 1,
            show_page_info: true,
            dark_mode: None, // Auto-detect by default
        }
    }
}

impl RenderOptions {
    /// Create new render options with defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the width in pixels.
    pub fn width(mut self, width: u32) -> Self {
        self.width = width;
        self
    }

    /// Set the page to render (1-indexed).
    pub fn page(mut self, page: u32) -> Self {
        self.page = page;
        self
    }

    /// Set whether to show page info.
    pub fn show_page_info(mut self, show: bool) -> Self {
        self.show_page_info = show;
        self
    }
}

// ---------------------------------------------------------------------------
// HistoryValue
// ---------------------------------------------------------------------------

/// A value that can be stored in the REPL history.
///
/// Results are stored as `ScorePartwise` (the IR), while expressions
/// are stored as `Sexpr` (the parsed AST).
#[derive(Debug, Clone)]
pub enum HistoryValue {
    /// An evaluated result (ScorePartwise IR)
    Result(Box<ScorePartwise>),
    /// An input expression (Sexpr AST)
    Expression(Sexpr),
}

// ---------------------------------------------------------------------------
// Session
// ---------------------------------------------------------------------------

/// A single REPL session.
///
/// Contains the accumulated score, evaluation environment, display settings,
/// and Lisp-style history variables. This type absorbs the former
/// `ReplSession` and adds identity, score, and environment.
///
/// # History Variables
///
/// Tracks evaluation history in Lisp style:
/// - `*`, `**`, `***` -- last 3 evaluated results
/// - `+`, `++`, `+++` -- last 3 input expressions
#[derive(Debug)]
pub struct Session {
    /// Unique session identifier (slug).
    id: SessionId,
    /// Session metadata (name, timestamps).
    metadata: SessionMetadata,
    /// The accumulated musical score (IR type).
    score: ScorePartwise,
    /// Evaluation environment (bindings, defaults).
    env: Environment,
    /// Next monotonic history index. Used in the prompt.
    next_index: u64,
    // --- Fields absorbed from ReplSession ---
    /// Current display mode.
    display_mode: DisplayMode,
    /// Render options for PNG output.
    render_options: RenderOptions,
    /// Last 3 evaluated results: [0]=*, [1]=**, [2]=***.
    results: [Option<ScorePartwise>; 3],
    /// Last 3 input expressions: [0]=+, [1]=++, [2]=+++.
    expressions: [Option<Sexpr>; 3],
    /// Whether we've warned about terminal image support.
    warned_terminal_support: bool,
    /// Typed history of all interactions in this session.
    history: Vec<HistoryEntry>,
}

/// Create an empty `ScorePartwise` suitable for a new session.
fn empty_score() -> ScorePartwise {
    ScorePartwise {
        version: Some("4.0".to_string()),
        work: None,
        movement_number: None,
        movement_title: None,
        identification: None,
        defaults: None,
        credits: vec![],
        part_list: PartList { content: vec![] },
        parts: vec![],
    }
}

impl Session {
    /// Create a new session with the given ID and name.
    ///
    /// The session starts with an empty score, default environment,
    /// default display mode (sexpr), and empty history.
    pub fn new(id: SessionId, name: impl Into<String>) -> Self {
        Self {
            id,
            metadata: SessionMetadata::new(name),
            score: empty_score(),
            env: Environment::default(),
            next_index: 1,
            display_mode: DisplayMode::default(),
            render_options: RenderOptions::default(),
            results: [None, None, None],
            expressions: [None, None, None],
            warned_terminal_support: false,
            history: Vec::new(),
        }
    }

    // --- Identity accessors ---

    /// Get the session ID.
    pub fn id(&self) -> &SessionId {
        &self.id
    }

    /// Get the session name.
    pub fn name(&self) -> &str {
        self.metadata.name()
    }

    /// Get the session metadata.
    pub fn metadata(&self) -> &SessionMetadata {
        &self.metadata
    }

    // --- Index ---

    /// Advance the history index and return the previous value.
    ///
    /// This is called after each input (whether successful or not)
    /// to keep the prompt counter monotonically increasing.
    pub fn advance_index(&mut self) -> u64 {
        let current = self.next_index;
        self.next_index += 1;
        current
    }

    /// Get the current (next) history index without advancing.
    pub fn next_index(&self) -> u64 {
        self.next_index
    }

    // --- Typed History ---

    /// Get a slice of all history entries for querying.
    pub fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    /// Push a history entry. Uses the next index automatically.
    ///
    /// Returns the index assigned to the new entry. This is the single
    /// entry point for creating indexed history entries, enforcing the
    /// monotonic, gapless index invariant.
    pub fn push_history(&mut self, kind: EntryKind) -> u64 {
        let idx = self.advance_index();
        let entry = HistoryEntry::new(idx, kind);
        self.history.push(entry);
        idx
    }

    // --- Score ---

    /// Get a reference to the accumulated score.
    pub fn score(&self) -> &ScorePartwise {
        &self.score
    }

    /// Get a mutable reference to the accumulated score.
    pub fn score_mut(&mut self) -> &mut ScorePartwise {
        &mut self.score
    }

    // --- Environment ---

    /// Get a reference to the evaluation environment.
    pub fn env(&self) -> &Environment {
        &self.env
    }

    /// Get a mutable reference to the evaluation environment.
    pub fn env_mut(&mut self) -> &mut Environment {
        &mut self.env
    }

    // --- Summary ---

    /// Create a summary of this session.
    ///
    /// The `is_active` field is always `false`; the caller (typically
    /// `SessionManager`) sets it to `true` for the active session.
    pub fn summary(&self) -> SessionSummary {
        let part_count = self.score.parts.len();
        let measure_count: usize = self.score.parts.iter().map(|p| p.measures.len()).sum();
        SessionSummary {
            id: self.id.clone(),
            name: self.metadata.name().to_string(),
            part_count,
            measure_count,
            is_active: false,
        }
    }

    // --- Display mode (preserved from ReplSession) ---

    /// Get the current display mode.
    pub fn display_mode(&self) -> DisplayMode {
        self.display_mode
    }

    /// Set the display mode.
    pub fn set_display_mode(&mut self, mode: DisplayMode) {
        self.display_mode = mode;
    }

    // --- Render options (preserved from ReplSession) ---

    /// Get the current render options (with dark_mode synced from session).
    pub fn render_options(&self) -> RenderOptions {
        self.render_options.clone()
    }

    /// Get mutable render options.
    pub fn render_options_mut(&mut self) -> &mut RenderOptions {
        &mut self.render_options
    }

    // --- Dark mode (preserved from ReplSession) ---

    /// Get the dark mode setting (None = auto, Some(true/false) = override).
    pub fn dark_mode(&self) -> Option<bool> {
        self.render_options.dark_mode
    }

    /// Set dark mode: None = auto-detect, Some(true) = on, Some(false) = off.
    pub fn set_dark_mode(&mut self, mode: Option<bool>) {
        self.render_options.dark_mode = mode;
    }

    // --- Terminal warning (preserved from ReplSession) ---

    /// Check if we've warned about terminal support.
    pub fn has_warned_terminal_support(&self) -> bool {
        self.warned_terminal_support
    }

    /// Mark that we've warned about terminal support.
    pub fn set_warned_terminal_support(&mut self) {
        self.warned_terminal_support = true;
    }

    // --- History variables (preserved from ReplSession) ---

    /// Store a new result, rotating the history.
    ///
    /// The new result becomes `*`, the old `*` becomes `**`, etc.
    pub fn push_result(&mut self, result: ScorePartwise) {
        // Rotate: *** = old **, ** = old *, * = new
        self.results[2] = self.results[1].take();
        self.results[1] = self.results[0].take();
        self.results[0] = Some(result);
    }

    /// Store a new expression, rotating the history.
    ///
    /// The new expression becomes `+`, the old `+` becomes `++`, etc.
    pub fn push_expression(&mut self, expr: Sexpr) {
        // Rotate: +++ = old ++, ++ = old +, + = new
        self.expressions[2] = self.expressions[1].take();
        self.expressions[1] = self.expressions[0].take();
        self.expressions[0] = Some(expr);
    }

    /// Get a result by symbol name.
    ///
    /// - `"*"` -> last result
    /// - `"**"` -> second-to-last result
    /// - `"***"` -> third-to-last result
    pub fn get_result(&self, symbol: &str) -> Option<&ScorePartwise> {
        match symbol {
            "*" => self.results[0].as_ref(),
            "**" => self.results[1].as_ref(),
            "***" => self.results[2].as_ref(),
            _ => None,
        }
    }

    /// Get an expression by symbol name.
    ///
    /// - `"+"` -> last expression
    /// - `"++"` -> second-to-last expression
    /// - `"+++"` -> third-to-last expression
    pub fn get_expression(&self, symbol: &str) -> Option<&Sexpr> {
        match symbol {
            "+" => self.expressions[0].as_ref(),
            "++" => self.expressions[1].as_ref(),
            "+++" => self.expressions[2].as_ref(),
            _ => None,
        }
    }

    /// Check if a symbol is a history variable.
    pub fn is_history_symbol(symbol: &str) -> bool {
        matches!(symbol, "*" | "**" | "***" | "+" | "++" | "+++")
    }

    /// Get a history value by symbol (either result or expression).
    pub fn get_history_value(&self, symbol: &str) -> Option<HistoryValue> {
        if let Some(result) = self.get_result(symbol) {
            Some(HistoryValue::Result(Box::new(result.clone())))
        } else {
            self.get_expression(symbol)
                .map(|e| HistoryValue::Expression(e.clone()))
        }
    }

    /// Check if there are any stored results.
    pub fn has_results(&self) -> bool {
        self.results[0].is_some()
    }

    /// Check if there are any stored expressions.
    pub fn has_expressions(&self) -> bool {
        self.expressions[0].is_some()
    }
}

// ---------------------------------------------------------------------------
// Backward-compatibility type alias
// ---------------------------------------------------------------------------

/// Type alias for backward compatibility during migration.
///
/// New code should use [`Session`] directly.
#[deprecated(note = "Use `Session` instead. ReplSession has been absorbed into Session.")]
pub type ReplSession = Session;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::score::Work;
    use crate::repl::history::{EntryKind, HistoryEntry};

    // Helper to create a minimal ScorePartwise for testing
    fn test_score(title: &str) -> ScorePartwise {
        ScorePartwise {
            version: Some("4.0".to_string()),
            work: Some(Work {
                work_title: Some(title.to_string()),
                ..Default::default()
            }),
            movement_number: None,
            movement_title: None,
            identification: None,
            defaults: None,
            credits: vec![],
            part_list: PartList { content: vec![] },
            parts: vec![],
        }
    }

    // Helper to create a test Sexpr
    fn test_sexpr(name: &str) -> Sexpr {
        Sexpr::List(vec![
            Sexpr::symbol("score"),
            Sexpr::keyword("title"),
            Sexpr::String(name.to_string()),
        ])
    }

    // Helper to create a session for testing
    fn test_session() -> Session {
        Session::new(SessionId::new("test-session"), "Test Session")
    }

    // ===================================================================
    // SessionId tests
    // ===================================================================

    #[test]
    fn test_session_id_display() {
        let id = SessionId::new("bach-chorale");
        assert_eq!(format!("{}", id), "bach-chorale");
    }

    #[test]
    fn test_session_id_as_ref_str() {
        let id = SessionId::new("my-session");
        let s: &str = id.as_ref();
        assert_eq!(s, "my-session");
    }

    #[test]
    fn test_session_id_equality() {
        let a = SessionId::new("session-1");
        let b = SessionId::new("session-1");
        assert_eq!(a, b);
    }

    #[test]
    fn test_session_id_inequality() {
        let a = SessionId::new("session-1");
        let b = SessionId::new("session-2");
        assert_ne!(a, b);
    }

    #[test]
    fn test_session_id_clone() {
        let original = SessionId::new("test");
        let cloned = original.clone();
        assert_eq!(original, cloned);
    }

    #[test]
    fn test_session_id_hash_consistency() {
        use std::collections::HashMap;
        let id = SessionId::new("test-id");
        let mut map = HashMap::new();
        map.insert(id.clone(), 42);
        assert_eq!(map.get(&id), Some(&42));
    }

    #[test]
    fn test_session_id_debug() {
        let id = SessionId::new("test");
        let debug = format!("{:?}", id);
        assert!(debug.contains("SessionId"));
        assert!(debug.contains("test"));
    }

    // ===================================================================
    // SessionMetadata tests
    // ===================================================================

    #[test]
    fn test_metadata_new_name() {
        let meta = SessionMetadata::new("Test Session");
        assert_eq!(meta.name(), "Test Session");
    }

    #[test]
    fn test_metadata_new_timestamps_are_recent() {
        let before = SystemTime::now();
        let meta = SessionMetadata::new("test");
        let after = SystemTime::now();

        // Created should be between before and after
        assert!(meta.created() >= before);
        assert!(meta.created() <= after);

        // Modified should equal created at construction
        assert_eq!(meta.created(), meta.modified());
    }

    #[test]
    fn test_metadata_touch_updates_modified() {
        let mut meta = SessionMetadata::new("test");
        let created = meta.created();

        // Small delay to ensure time advances
        std::thread::sleep(std::time::Duration::from_millis(10));
        meta.touch();

        // Created unchanged, modified advanced
        assert_eq!(meta.created(), created);
        assert!(meta.modified() > created);
    }

    #[test]
    fn test_metadata_name_from_string() {
        let name = String::from("Dynamic Name");
        let meta = SessionMetadata::new(name);
        assert_eq!(meta.name(), "Dynamic Name");
    }

    #[test]
    fn test_metadata_clone() {
        let meta = SessionMetadata::new("Original");
        let cloned = meta.clone();
        assert_eq!(cloned.name(), "Original");
        assert_eq!(cloned.created(), meta.created());
    }

    #[test]
    fn test_metadata_debug() {
        let meta = SessionMetadata::new("debug-test");
        let debug = format!("{:?}", meta);
        assert!(debug.contains("SessionMetadata"));
        assert!(debug.contains("debug-test"));
    }

    // ===================================================================
    // SessionSummary tests
    // ===================================================================

    #[test]
    fn test_summary_debug() {
        let summary = SessionSummary {
            id: SessionId::new("test"),
            name: "Test".to_string(),
            part_count: 0,
            measure_count: 0,
            is_active: false,
        };
        let debug = format!("{:?}", summary);
        assert!(debug.contains("SessionSummary"));
    }

    #[test]
    fn test_summary_clone() {
        let summary = SessionSummary {
            id: SessionId::new("test"),
            name: "Test".to_string(),
            part_count: 2,
            measure_count: 8,
            is_active: true,
        };
        let cloned = summary.clone();
        assert_eq!(cloned.id, summary.id);
        assert_eq!(cloned.name, summary.name);
        assert_eq!(cloned.part_count, summary.part_count);
        assert_eq!(cloned.measure_count, summary.measure_count);
        assert_eq!(cloned.is_active, summary.is_active);
    }

    // ===================================================================
    // DisplayMode tests
    // ===================================================================

    #[test]
    fn test_display_mode_default() {
        assert_eq!(DisplayMode::default(), DisplayMode::Sexpr);
    }

    #[test]
    fn test_display_mode_parse() {
        assert_eq!(DisplayMode::parse("sexpr"), Some(DisplayMode::Sexpr));
        assert_eq!(DisplayMode::parse("sexp"), Some(DisplayMode::Sexpr));
        assert_eq!(DisplayMode::parse("s"), Some(DisplayMode::Sexpr));
        assert_eq!(DisplayMode::parse("musicxml"), Some(DisplayMode::MusicXml));
        assert_eq!(DisplayMode::parse("xml"), Some(DisplayMode::MusicXml));
        assert_eq!(DisplayMode::parse("mei"), Some(DisplayMode::Mei));
        assert_eq!(DisplayMode::parse("m"), Some(DisplayMode::Mei));
        assert_eq!(DisplayMode::parse("midi"), Some(DisplayMode::Midi));
        assert_eq!(DisplayMode::parse("mid"), Some(DisplayMode::Midi));
        assert_eq!(DisplayMode::parse("png"), Some(DisplayMode::Png));
        assert_eq!(DisplayMode::parse("render"), Some(DisplayMode::Png));
        assert_eq!(DisplayMode::parse("silent"), Some(DisplayMode::Silent));
        assert_eq!(DisplayMode::parse("quiet"), Some(DisplayMode::Silent));
        assert_eq!(DisplayMode::parse("invalid"), None);
    }

    #[test]
    fn test_display_mode_parse_case_insensitive() {
        assert_eq!(DisplayMode::parse("SEXPR"), Some(DisplayMode::Sexpr));
        assert_eq!(DisplayMode::parse("MusicXML"), Some(DisplayMode::MusicXml));
        assert_eq!(DisplayMode::parse("MEI"), Some(DisplayMode::Mei));
        assert_eq!(DisplayMode::parse("MIDI"), Some(DisplayMode::Midi));
        assert_eq!(DisplayMode::parse("PNG"), Some(DisplayMode::Png));
    }

    #[test]
    fn test_display_mode_name() {
        assert_eq!(DisplayMode::Sexpr.name(), "sexpr");
        assert_eq!(DisplayMode::MusicXml.name(), "musicxml");
        assert_eq!(DisplayMode::Mei.name(), "mei");
        assert_eq!(DisplayMode::Midi.name(), "midi");
        assert_eq!(DisplayMode::Png.name(), "png");
        assert_eq!(DisplayMode::Silent.name(), "silent");
    }

    // ===================================================================
    // RenderOptions tests
    // ===================================================================

    #[test]
    fn test_render_options_default() {
        let opts = RenderOptions::default();
        assert_eq!(opts.width, 800);
        assert_eq!(opts.page, 1);
        assert!(opts.show_page_info);
    }

    #[test]
    fn test_render_options_builder() {
        let opts = RenderOptions::new()
            .width(1200)
            .page(2)
            .show_page_info(false);
        assert_eq!(opts.width, 1200);
        assert_eq!(opts.page, 2);
        assert!(!opts.show_page_info);
    }

    // ===================================================================
    // Session construction and identity tests
    // ===================================================================

    #[test]
    fn test_session_new_id() {
        let session = test_session();
        assert_eq!(session.id().as_ref(), "test-session");
    }

    #[test]
    fn test_session_new_name() {
        let session = test_session();
        assert_eq!(session.name(), "Test Session");
    }

    #[test]
    fn test_session_new_metadata() {
        let session = test_session();
        assert_eq!(session.metadata().name(), "Test Session");
    }

    #[test]
    fn test_session_new_empty_score() {
        let session = test_session();
        assert!(session.score().parts.is_empty());
    }

    #[test]
    fn test_session_new_default_env() {
        let session = test_session();
        assert_eq!(session.env().current_part(), 0);
    }

    #[test]
    fn test_session_new_initial_index() {
        let session = test_session();
        assert_eq!(session.next_index(), 1);
    }

    #[test]
    fn test_session_new_default_display_mode() {
        let session = test_session();
        assert_eq!(session.display_mode(), DisplayMode::Sexpr);
    }

    #[test]
    fn test_session_new_no_results() {
        let session = test_session();
        assert!(!session.has_results());
    }

    #[test]
    fn test_session_new_no_expressions() {
        let session = test_session();
        assert!(!session.has_expressions());
    }

    // ===================================================================
    // Session advance_index tests
    // ===================================================================

    #[test]
    fn test_session_advance_index_returns_current() {
        let mut session = test_session();
        assert_eq!(session.advance_index(), 1);
    }

    #[test]
    fn test_session_advance_index_increments() {
        let mut session = test_session();
        session.advance_index();
        assert_eq!(session.next_index(), 2);
    }

    #[test]
    fn test_session_advance_index_monotonic() {
        let mut session = test_session();
        let first = session.advance_index();
        let second = session.advance_index();
        let third = session.advance_index();
        assert_eq!(first, 1);
        assert_eq!(second, 2);
        assert_eq!(third, 3);
        assert_eq!(session.next_index(), 4);
    }

    // ===================================================================
    // Session history (typed) tests
    // ===================================================================

    #[test]
    fn test_session_history_initially_empty() {
        let session = test_session();
        assert!(session.history().is_empty());
    }

    #[test]
    fn test_session_push_history_returns_index() {
        let mut session = test_session();
        let idx = session.push_history(EntryKind::Eval {
            input: "(note c4 :q)".to_string(),
            result: None,
            error: None,
        });
        assert_eq!(idx, 1);
    }

    #[test]
    fn test_session_push_history_advances_index() {
        let mut session = test_session();
        session.push_history(EntryKind::Eval {
            input: "first".to_string(),
            result: None,
            error: None,
        });
        assert_eq!(session.next_index(), 2);
    }

    #[test]
    fn test_session_push_history_stores_entry() {
        let mut session = test_session();
        session.push_history(EntryKind::Eval {
            input: "(note c4 :q)".to_string(),
            result: Some("(score ...)".to_string()),
            error: None,
        });

        assert_eq!(session.history().len(), 1);
        assert_eq!(session.history()[0].index(), 1);
        assert!(session.history()[0].is_eval());
    }

    #[test]
    fn test_session_push_history_monotonic_indices() {
        let mut session = test_session();

        let idx1 = session.push_history(EntryKind::Eval {
            input: "first".to_string(),
            result: None,
            error: None,
        });
        let idx2 = session.push_history(EntryKind::Command {
            raw: "help".to_string(),
            output: None,
        });
        let idx3 = session.push_history(EntryKind::Eval {
            input: "third".to_string(),
            result: None,
            error: None,
        });

        assert_eq!(idx1, 1);
        assert_eq!(idx2, 2);
        assert_eq!(idx3, 3);
        assert_eq!(session.history().len(), 3);
    }

    #[test]
    fn test_session_push_history_different_kinds() {
        let mut session = test_session();

        session.push_history(EntryKind::Eval {
            input: "eval".to_string(),
            result: None,
            error: None,
        });
        session.push_history(EntryKind::Command {
            raw: "cmd".to_string(),
            output: None,
        });

        assert!(session.history()[0].is_eval());
        assert!(session.history()[1].is_command());
    }

    #[test]
    fn test_session_history_returns_slice() {
        let mut session = test_session();
        session.push_history(EntryKind::Eval {
            input: "test".to_string(),
            result: None,
            error: None,
        });

        // Verify it returns &[HistoryEntry] (AP-02)
        let history: &[HistoryEntry] = session.history();
        assert_eq!(history.len(), 1);
    }

    // ===================================================================
    // Session score access tests
    // ===================================================================

    #[test]
    fn test_session_score_mut_modification() {
        let mut session = test_session();
        session.score_mut().movement_title = Some("New Title".to_string());
        assert_eq!(
            session.score().movement_title,
            Some("New Title".to_string())
        );
    }

    // ===================================================================
    // Session environment access tests
    // ===================================================================

    #[test]
    fn test_session_env_mut_modification() {
        let mut session = test_session();
        session.env_mut().set_current_part(5);
        assert_eq!(session.env().current_part(), 5);
    }

    // ===================================================================
    // Session summary tests
    // ===================================================================

    #[test]
    fn test_session_summary_empty_score() {
        let session = test_session();
        let summary = session.summary();
        assert_eq!(summary.id.as_ref(), "test-session");
        assert_eq!(summary.name, "Test Session");
        assert_eq!(summary.part_count, 0);
        assert_eq!(summary.measure_count, 0);
        assert!(!summary.is_active);
    }

    #[test]
    fn test_session_summary_with_parts() {
        use crate::ir::measure::Measure;
        use crate::ir::part::Part;

        let mut session = test_session();
        session.score_mut().parts.push(Part {
            id: "P1".to_string(),
            measures: vec![
                Measure {
                    number: "1".to_string(),
                    ..empty_measure()
                },
                Measure {
                    number: "2".to_string(),
                    ..empty_measure()
                },
            ],
        });
        session.score_mut().parts.push(Part {
            id: "P2".to_string(),
            measures: vec![Measure {
                number: "1".to_string(),
                ..empty_measure()
            }],
        });

        let summary = session.summary();
        assert_eq!(summary.part_count, 2);
        assert_eq!(summary.measure_count, 3);
    }

    // ===================================================================
    // Session display mode tests (preserved from ReplSession)
    // ===================================================================

    #[test]
    fn test_session_set_display_mode() {
        let mut session = test_session();
        assert_eq!(session.display_mode(), DisplayMode::Sexpr);

        session.set_display_mode(DisplayMode::Png);
        assert_eq!(session.display_mode(), DisplayMode::Png);

        session.set_display_mode(DisplayMode::MusicXml);
        assert_eq!(session.display_mode(), DisplayMode::MusicXml);
    }

    // ===================================================================
    // Session dark mode tests
    // ===================================================================

    #[test]
    fn test_session_dark_mode_default() {
        let session = test_session();
        assert!(session.dark_mode().is_none());
    }

    #[test]
    fn test_session_dark_mode_set_on() {
        let mut session = test_session();
        session.set_dark_mode(Some(true));
        assert_eq!(session.dark_mode(), Some(true));
    }

    #[test]
    fn test_session_dark_mode_set_off() {
        let mut session = test_session();
        session.set_dark_mode(Some(false));
        assert_eq!(session.dark_mode(), Some(false));
    }

    #[test]
    fn test_session_dark_mode_set_auto() {
        let mut session = test_session();
        session.set_dark_mode(Some(true));
        session.set_dark_mode(None);
        assert!(session.dark_mode().is_none());
    }

    // ===================================================================
    // Session render options tests
    // ===================================================================

    #[test]
    fn test_session_render_options_syncs_dark_mode() {
        let mut session = test_session();
        session.set_dark_mode(Some(true));
        let opts = session.render_options();
        assert_eq!(opts.dark_mode, Some(true));
    }

    #[test]
    fn test_session_render_options_mut() {
        let mut session = test_session();
        session.render_options_mut().width = 1200;
        assert_eq!(session.render_options().width, 1200);
    }

    // ===================================================================
    // Session terminal warning tests
    // ===================================================================

    #[test]
    fn test_session_terminal_warning() {
        let mut session = test_session();
        assert!(!session.has_warned_terminal_support());

        session.set_warned_terminal_support();
        assert!(session.has_warned_terminal_support());
    }

    // ===================================================================
    // Session result history tests (preserved from ReplSession)
    // ===================================================================

    #[test]
    fn test_session_push_result_single() {
        let mut session = test_session();
        session.push_result(test_score("First"));

        assert!(session.has_results());
        assert!(session.get_result("*").is_some());
        assert!(session.get_result("**").is_none());
        assert!(session.get_result("***").is_none());
    }

    #[test]
    fn test_session_push_result_rotation() {
        let mut session = test_session();
        session.push_result(test_score("First"));
        session.push_result(test_score("Second"));
        session.push_result(test_score("Third"));

        let star = session.get_result("*").unwrap();
        let star_star = session.get_result("**").unwrap();
        let star_star_star = session.get_result("***").unwrap();

        assert_eq!(
            star.work.as_ref().unwrap().work_title,
            Some("Third".to_string())
        );
        assert_eq!(
            star_star.work.as_ref().unwrap().work_title,
            Some("Second".to_string())
        );
        assert_eq!(
            star_star_star.work.as_ref().unwrap().work_title,
            Some("First".to_string())
        );
    }

    #[test]
    fn test_session_push_result_overflow() {
        let mut session = test_session();
        session.push_result(test_score("First"));
        session.push_result(test_score("Second"));
        session.push_result(test_score("Third"));
        session.push_result(test_score("Fourth"));

        let star = session.get_result("*").unwrap();
        let star_star_star = session.get_result("***").unwrap();

        assert_eq!(
            star.work.as_ref().unwrap().work_title,
            Some("Fourth".to_string())
        );
        assert_eq!(
            star_star_star.work.as_ref().unwrap().work_title,
            Some("Second".to_string())
        );
    }

    // ===================================================================
    // Session expression history tests (preserved from ReplSession)
    // ===================================================================

    #[test]
    fn test_session_push_expression_single() {
        let mut session = test_session();
        session.push_expression(test_sexpr("First"));

        assert!(session.has_expressions());
        assert!(session.get_expression("+").is_some());
        assert!(session.get_expression("++").is_none());
        assert!(session.get_expression("+++").is_none());
    }

    #[test]
    fn test_session_push_expression_rotation() {
        let mut session = test_session();
        session.push_expression(test_sexpr("First"));
        session.push_expression(test_sexpr("Second"));
        session.push_expression(test_sexpr("Third"));

        let plus = session.get_expression("+").unwrap();
        let plus_plus = session.get_expression("++").unwrap();
        let plus_plus_plus = session.get_expression("+++").unwrap();

        assert!(matches!(plus, Sexpr::List(_)));
        assert!(matches!(plus_plus, Sexpr::List(_)));
        assert!(matches!(plus_plus_plus, Sexpr::List(_)));
    }

    // ===================================================================
    // History symbol tests
    // ===================================================================

    #[test]
    fn test_is_history_symbol() {
        assert!(Session::is_history_symbol("*"));
        assert!(Session::is_history_symbol("**"));
        assert!(Session::is_history_symbol("***"));
        assert!(Session::is_history_symbol("+"));
        assert!(Session::is_history_symbol("++"));
        assert!(Session::is_history_symbol("+++"));
        assert!(!Session::is_history_symbol("****"));
        assert!(!Session::is_history_symbol("++++"));
        assert!(!Session::is_history_symbol("foo"));
    }

    #[test]
    fn test_get_result_invalid_symbol() {
        let session = test_session();
        assert!(session.get_result("foo").is_none());
        assert!(session.get_result("****").is_none());
        assert!(session.get_result("+").is_none());
    }

    #[test]
    fn test_get_expression_invalid_symbol() {
        let session = test_session();
        assert!(session.get_expression("foo").is_none());
        assert!(session.get_expression("++++").is_none());
        assert!(session.get_expression("*").is_none());
    }

    // ===================================================================
    // get_history_value tests
    // ===================================================================

    #[test]
    fn test_get_history_value_result() {
        let mut session = test_session();
        session.push_result(test_score("Test"));

        let value = session.get_history_value("*");
        assert!(matches!(value, Some(HistoryValue::Result(_))));
    }

    #[test]
    fn test_get_history_value_expression() {
        let mut session = test_session();
        session.push_expression(test_sexpr("Test"));

        let value = session.get_history_value("+");
        assert!(matches!(value, Some(HistoryValue::Expression(_))));
    }

    #[test]
    fn test_get_history_value_none() {
        let session = test_session();
        assert!(session.get_history_value("*").is_none());
        assert!(session.get_history_value("+").is_none());
        assert!(session.get_history_value("foo").is_none());
    }

    // ===================================================================
    // Session Debug trait test
    // ===================================================================

    #[test]
    fn test_session_debug() {
        let session = test_session();
        let debug = format!("{:?}", session);
        assert!(debug.contains("Session"));
        assert!(debug.contains("test-session"));
    }

    // ===================================================================
    // empty_score helper test
    // ===================================================================

    #[test]
    fn test_empty_score_has_version() {
        let score = empty_score();
        assert_eq!(score.version, Some("4.0".to_string()));
    }

    #[test]
    fn test_empty_score_has_no_parts() {
        let score = empty_score();
        assert!(score.parts.is_empty());
    }

    #[test]
    fn test_empty_score_has_no_work() {
        let score = empty_score();
        assert!(score.work.is_none());
    }

    // Helper for creating empty measures in tests
    fn empty_measure() -> crate::ir::measure::Measure {
        crate::ir::measure::Measure {
            number: String::new(),
            implicit: None,
            non_controlling: None,
            width: None,
            content: vec![],
        }
    }

    #[test]
    fn test_render_options_mut_override_is_shared_with_session() {
        let mut s = Session::new(SessionId::new("counterpoint"), "Counterpoint");
        for mode in [Some(true), Some(false), None] {
            s.render_options_mut().dark_mode = mode;
            assert_eq!(s.dark_mode(), mode);
            assert_eq!(s.render_options().dark_mode, mode);
        }
    }
}
