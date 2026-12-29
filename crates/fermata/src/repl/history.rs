//! Typed history: every REPL interaction as a numbered, timestamped entry.
//!
//! [`HistoryEntry`] records are created exclusively through
//! [`Session::push_history`](super::session::Session::push_history),
//! which assigns monotonic, gapless, 1-based indices.
//!
//! Two [`EntryKind`] variants are used by the REPL loop in this milestone:
//! **Eval** and **Command**. The remaining three (AiMessage, UserMessage,
//! System) are defined now to avoid breaking API changes when Milestone 4
//! activates them.

use std::fmt;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// HistoryEntry
// ---------------------------------------------------------------------------

/// A single history entry.
///
/// Fields are private to enforce the invariant that entries can only be
/// created through [`Session::push_history`](super::session::Session::push_history),
/// which assigns a monotonic, gapless index. Use accessor methods to read
/// the fields.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    index: u64,
    #[serde(with = "systemtime_serde")]
    timestamp: SystemTime,
    kind: EntryKind,
}

impl HistoryEntry {
    /// Create an entry with the given index and the current timestamp.
    ///
    /// This constructor is `pub(super)` so that only
    /// [`Session::push_history`](super::session::Session::push_history) can
    /// create entries, enforcing the monotonic index invariant.
    pub(super) fn new(index: u64, kind: EntryKind) -> Self {
        Self {
            index,
            timestamp: SystemTime::now(),
            kind,
        }
    }

    /// Get the entry's 1-based index.
    pub fn index(&self) -> u64 {
        self.index
    }

    /// Get the entry's timestamp.
    pub fn timestamp(&self) -> SystemTime {
        self.timestamp
    }

    /// Get a reference to the entry kind.
    pub fn kind(&self) -> &EntryKind {
        &self.kind
    }

    /// Check if this is an Eval entry.
    pub fn is_eval(&self) -> bool {
        matches!(self.kind, EntryKind::Eval { .. })
    }

    /// Check if this is a Command entry.
    pub fn is_command(&self) -> bool {
        matches!(self.kind, EntryKind::Command { .. })
    }

    /// Get the searchable text content of this entry.
    ///
    /// Returns the input for Eval entries, the raw command for Command entries,
    /// the content for message entries, and an event description for System entries.
    pub fn text_content(&self) -> &str {
        match &self.kind {
            EntryKind::Eval { input, .. } => input,
            EntryKind::Command { raw, .. } => raw,
            EntryKind::AiMessage { content, .. } => content,
            EntryKind::UserMessage { content } => content,
            EntryKind::System { event } => event.description(),
        }
    }

    /// Get a short type label for display.
    pub fn type_label(&self) -> &'static str {
        match &self.kind {
            EntryKind::Eval { .. } => "eval",
            EntryKind::Command { .. } => "cmd",
            EntryKind::AiMessage { .. } => "ai",
            EntryKind::UserMessage { .. } => "user",
            EntryKind::System { .. } => "sys",
        }
    }
}

// ---------------------------------------------------------------------------
// EntryKind
// ---------------------------------------------------------------------------

/// The type of a history entry.
///
/// All five variants are defined now. Only `Eval` and `Command` are created
/// by the REPL loop in this milestone. The remaining three arrive in
/// Milestone 4 (6b).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EntryKind {
    /// An evaluated expression.
    Eval {
        /// Raw source text.
        input: String,
        /// Display representation of the result, if successful.
        result: Option<String>,
        /// Error message, if evaluation failed.
        error: Option<String>,
    },
    /// A REPL command (without the leading `:`).
    Command {
        /// Full command text (without `:`).
        raw: String,
        /// Command output, if any.
        output: Option<String>,
    },
    /// A message from an AI assistant.
    AiMessage {
        /// Message content.
        content: String,
        /// Source of the message (e.g., "mcp", "test-inject").
        source: String,
    },
    /// A message from the user (chat).
    UserMessage {
        /// Message content.
        content: String,
    },
    /// A system event.
    System {
        /// The event that occurred.
        event: SystemEvent,
    },
}

// ---------------------------------------------------------------------------
// SystemEvent
// ---------------------------------------------------------------------------

/// System events recorded in history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SystemEvent {
    /// A new session was created.
    SessionCreated {
        /// Name of the created session.
        name: String,
    },
    /// The active session was switched.
    SessionSwitched {
        /// Name of the previous session.
        from: String,
        /// Name of the new session.
        to: String,
    },
    /// The REPL was started.
    ReplStarted,
    /// The REPL is shutting down.
    ReplShutdown,
}

impl SystemEvent {
    /// Get a human-readable description of the event.
    pub fn description(&self) -> &str {
        match self {
            Self::SessionCreated { name } => name,
            Self::SessionSwitched { to, .. } => to,
            Self::ReplStarted => "REPL started",
            Self::ReplShutdown => "REPL shutdown",
        }
    }
}

impl fmt::Display for SystemEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SessionCreated { name } => write!(f, "Session '{}' created", name),
            Self::SessionSwitched { from, to } => {
                write!(f, "Switched session: '{}' -> '{}'", from, to)
            }
            Self::ReplStarted => write!(f, "REPL started"),
            Self::ReplShutdown => write!(f, "REPL shutdown"),
        }
    }
}

// ---------------------------------------------------------------------------
// EntryKindFilter
// ---------------------------------------------------------------------------

/// Filter for entry kinds in queries.
///
/// This is a fieldless enum used in [`HistoryQuery`](super::query::HistoryQuery)
/// to filter entries by their kind. It derives `Copy` because it is cheap to
/// copy and is used in comparisons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKindFilter {
    /// Match [`EntryKind::Eval`] entries.
    Eval,
    /// Match [`EntryKind::Command`] entries.
    Command,
    /// Match [`EntryKind::AiMessage`] entries.
    AiMessage,
    /// Match [`EntryKind::UserMessage`] entries.
    UserMessage,
    /// Match [`EntryKind::System`] entries.
    System,
}

impl EntryKindFilter {
    /// Check if the given entry matches this filter.
    pub fn matches(&self, entry: &HistoryEntry) -> bool {
        match self {
            Self::Eval => entry.is_eval(),
            Self::Command => entry.is_command(),
            Self::AiMessage => matches!(entry.kind(), EntryKind::AiMessage { .. }),
            Self::UserMessage => matches!(entry.kind(), EntryKind::UserMessage { .. }),
            Self::System => matches!(entry.kind(), EntryKind::System { .. }),
        }
    }
}

// ---------------------------------------------------------------------------
// SystemTime serde helper
// ---------------------------------------------------------------------------

/// Custom serde helper for `SystemTime` portability.
///
/// Serializes as seconds since UNIX epoch (f64) to handle sub-second precision.
mod systemtime_serde {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use serde::{self, Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(time: &SystemTime, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let duration = time.duration_since(UNIX_EPOCH).unwrap_or_default();
        let secs_f64 = duration.as_secs_f64();
        serializer.serialize_f64(secs_f64)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<SystemTime, D::Error>
    where
        D: Deserializer<'de>,
    {
        let secs_f64 = f64::deserialize(deserializer)?;
        let duration = Duration::try_from_secs_f64(secs_f64).map_err(serde::de::Error::custom)?;
        UNIX_EPOCH
            .checked_add(duration)
            .ok_or_else(|| serde::de::Error::custom("history timestamp outside system time range"))
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to create a test Eval entry
    fn eval_entry(index: u64, input: &str, result: Option<&str>) -> HistoryEntry {
        HistoryEntry {
            index,
            timestamp: SystemTime::now(),
            kind: EntryKind::Eval {
                input: input.to_string(),
                result: result.map(|s| s.to_string()),
                error: None,
            },
        }
    }

    // Helper to create a test Command entry
    fn command_entry(index: u64, raw: &str, output: Option<&str>) -> HistoryEntry {
        HistoryEntry {
            index,
            timestamp: SystemTime::now(),
            kind: EntryKind::Command {
                raw: raw.to_string(),
                output: output.map(|s| s.to_string()),
            },
        }
    }

    // ===================================================================
    // HistoryEntry::new tests
    // ===================================================================

    #[test]
    fn test_history_entry_new_index() {
        let entry = HistoryEntry::new(
            42,
            EntryKind::Eval {
                input: "test".to_string(),
                result: None,
                error: None,
            },
        );
        assert_eq!(entry.index(), 42);
    }

    #[test]
    fn test_history_entry_new_timestamp_is_recent() {
        let before = SystemTime::now();
        let entry = HistoryEntry::new(
            1,
            EntryKind::Command {
                raw: "help".to_string(),
                output: None,
            },
        );
        let after = SystemTime::now();

        assert!(entry.timestamp() >= before);
        assert!(entry.timestamp() <= after);
    }

    #[test]
    fn test_history_entry_new_kind() {
        let entry = HistoryEntry::new(
            1,
            EntryKind::Eval {
                input: "(note c4 :q)".to_string(),
                result: Some("(score ...)".to_string()),
                error: None,
            },
        );
        assert!(matches!(entry.kind(), EntryKind::Eval { .. }));
    }

    // ===================================================================
    // HistoryEntry accessor tests
    // ===================================================================

    #[test]
    fn test_history_entry_index_accessor() {
        let entry = eval_entry(7, "test", None);
        assert_eq!(entry.index(), 7);
    }

    #[test]
    fn test_history_entry_timestamp_accessor() {
        let entry = eval_entry(1, "test", None);
        // Timestamp should be valid (after UNIX epoch)
        assert!(
            entry
                .timestamp()
                .duration_since(SystemTime::UNIX_EPOCH)
                .is_ok()
        );
    }

    #[test]
    fn test_history_entry_kind_accessor() {
        let entry = command_entry(1, "help", Some("Help text"));
        match entry.kind() {
            EntryKind::Command { raw, output } => {
                assert_eq!(raw, "help");
                assert_eq!(output.as_deref(), Some("Help text"));
            }
            _ => panic!("Expected Command kind"),
        }
    }

    // ===================================================================
    // HistoryEntry::is_eval / is_command tests
    // ===================================================================

    #[test]
    fn test_history_entry_is_eval_true() {
        let entry = eval_entry(1, "test", None);
        assert!(entry.is_eval());
    }

    #[test]
    fn test_history_entry_is_eval_false_for_command() {
        let entry = command_entry(1, "help", None);
        assert!(!entry.is_eval());
    }

    #[test]
    fn test_history_entry_is_command_true() {
        let entry = command_entry(1, "help", None);
        assert!(entry.is_command());
    }

    #[test]
    fn test_history_entry_is_command_false_for_eval() {
        let entry = eval_entry(1, "test", None);
        assert!(!entry.is_command());
    }

    // ===================================================================
    // HistoryEntry::text_content tests
    // ===================================================================

    #[test]
    fn test_text_content_eval() {
        let entry = eval_entry(1, "(note c4 :q)", None);
        assert_eq!(entry.text_content(), "(note c4 :q)");
    }

    #[test]
    fn test_text_content_command() {
        let entry = command_entry(1, "help commands", None);
        assert_eq!(entry.text_content(), "help commands");
    }

    #[test]
    fn test_text_content_ai_message() {
        let entry = HistoryEntry {
            index: 1,
            timestamp: SystemTime::now(),
            kind: EntryKind::AiMessage {
                content: "Hello from AI".to_string(),
                source: "test".to_string(),
            },
        };
        assert_eq!(entry.text_content(), "Hello from AI");
    }

    #[test]
    fn test_text_content_user_message() {
        let entry = HistoryEntry {
            index: 1,
            timestamp: SystemTime::now(),
            kind: EntryKind::UserMessage {
                content: "Hello from user".to_string(),
            },
        };
        assert_eq!(entry.text_content(), "Hello from user");
    }

    #[test]
    fn test_text_content_system_event() {
        let entry = HistoryEntry {
            index: 1,
            timestamp: SystemTime::now(),
            kind: EntryKind::System {
                event: SystemEvent::ReplStarted,
            },
        };
        assert_eq!(entry.text_content(), "REPL started");
    }

    // ===================================================================
    // HistoryEntry::type_label tests
    // ===================================================================

    #[test]
    fn test_type_label_eval() {
        let entry = eval_entry(1, "test", None);
        assert_eq!(entry.type_label(), "eval");
    }

    #[test]
    fn test_type_label_command() {
        let entry = command_entry(1, "help", None);
        assert_eq!(entry.type_label(), "cmd");
    }

    #[test]
    fn test_type_label_ai_message() {
        let entry = HistoryEntry {
            index: 1,
            timestamp: SystemTime::now(),
            kind: EntryKind::AiMessage {
                content: "test".to_string(),
                source: "test".to_string(),
            },
        };
        assert_eq!(entry.type_label(), "ai");
    }

    #[test]
    fn test_type_label_user_message() {
        let entry = HistoryEntry {
            index: 1,
            timestamp: SystemTime::now(),
            kind: EntryKind::UserMessage {
                content: "test".to_string(),
            },
        };
        assert_eq!(entry.type_label(), "user");
    }

    #[test]
    fn test_type_label_system() {
        let entry = HistoryEntry {
            index: 1,
            timestamp: SystemTime::now(),
            kind: EntryKind::System {
                event: SystemEvent::ReplStarted,
            },
        };
        assert_eq!(entry.type_label(), "sys");
    }

    // ===================================================================
    // EntryKind variant tests
    // ===================================================================

    #[test]
    fn test_entry_kind_eval_with_result() {
        let kind = EntryKind::Eval {
            input: "(note c4 :q)".to_string(),
            result: Some("(score ...)".to_string()),
            error: None,
        };
        assert!(matches!(kind, EntryKind::Eval { .. }));
    }

    #[test]
    fn test_entry_kind_eval_with_error() {
        let kind = EntryKind::Eval {
            input: "(note xyz)".to_string(),
            result: None,
            error: Some("Invalid pitch: xyz".to_string()),
        };
        if let EntryKind::Eval { error, .. } = &kind {
            assert_eq!(error.as_deref(), Some("Invalid pitch: xyz"));
        }
    }

    #[test]
    fn test_entry_kind_command_with_output() {
        let kind = EntryKind::Command {
            raw: "settings".to_string(),
            output: Some("display mode: sexpr".to_string()),
        };
        if let EntryKind::Command { raw, output } = &kind {
            assert_eq!(raw, "settings");
            assert!(output.is_some());
        }
    }

    #[test]
    fn test_entry_kind_command_no_output() {
        let kind = EntryKind::Command {
            raw: "clear".to_string(),
            output: None,
        };
        if let EntryKind::Command { output, .. } = &kind {
            assert!(output.is_none());
        }
    }

    #[test]
    fn test_entry_kind_ai_message() {
        let kind = EntryKind::AiMessage {
            content: "Suggestion".to_string(),
            source: "mcp".to_string(),
        };
        if let EntryKind::AiMessage { content, source } = &kind {
            assert_eq!(content, "Suggestion");
            assert_eq!(source, "mcp");
        }
    }

    #[test]
    fn test_entry_kind_user_message() {
        let kind = EntryKind::UserMessage {
            content: "Hello".to_string(),
        };
        if let EntryKind::UserMessage { content } = &kind {
            assert_eq!(content, "Hello");
        }
    }

    #[test]
    fn test_entry_kind_system() {
        let kind = EntryKind::System {
            event: SystemEvent::ReplStarted,
        };
        assert!(matches!(kind, EntryKind::System { .. }));
    }

    // ===================================================================
    // SystemEvent tests
    // ===================================================================

    #[test]
    fn test_system_event_session_created_description() {
        let event = SystemEvent::SessionCreated {
            name: "My Session".to_string(),
        };
        assert_eq!(event.description(), "My Session");
    }

    #[test]
    fn test_system_event_session_switched_description() {
        let event = SystemEvent::SessionSwitched {
            from: "old".to_string(),
            to: "new".to_string(),
        };
        assert_eq!(event.description(), "new");
    }

    #[test]
    fn test_system_event_repl_started_description() {
        let event = SystemEvent::ReplStarted;
        assert_eq!(event.description(), "REPL started");
    }

    #[test]
    fn test_system_event_repl_shutdown_description() {
        let event = SystemEvent::ReplShutdown;
        assert_eq!(event.description(), "REPL shutdown");
    }

    #[test]
    fn test_system_event_display_session_created() {
        let event = SystemEvent::SessionCreated {
            name: "Bach Chorale".to_string(),
        };
        assert_eq!(format!("{}", event), "Session 'Bach Chorale' created");
    }

    #[test]
    fn test_system_event_display_session_switched() {
        let event = SystemEvent::SessionSwitched {
            from: "old".to_string(),
            to: "new".to_string(),
        };
        assert_eq!(format!("{}", event), "Switched session: 'old' -> 'new'");
    }

    #[test]
    fn test_system_event_display_repl_started() {
        let event = SystemEvent::ReplStarted;
        assert_eq!(format!("{}", event), "REPL started");
    }

    #[test]
    fn test_system_event_display_repl_shutdown() {
        let event = SystemEvent::ReplShutdown;
        assert_eq!(format!("{}", event), "REPL shutdown");
    }

    // ===================================================================
    // EntryKindFilter tests
    // ===================================================================

    #[test]
    fn test_filter_eval_matches_eval() {
        let entry = eval_entry(1, "test", None);
        assert!(EntryKindFilter::Eval.matches(&entry));
    }

    #[test]
    fn test_filter_eval_does_not_match_command() {
        let entry = command_entry(1, "help", None);
        assert!(!EntryKindFilter::Eval.matches(&entry));
    }

    #[test]
    fn test_filter_command_matches_command() {
        let entry = command_entry(1, "help", None);
        assert!(EntryKindFilter::Command.matches(&entry));
    }

    #[test]
    fn test_filter_command_does_not_match_eval() {
        let entry = eval_entry(1, "test", None);
        assert!(!EntryKindFilter::Command.matches(&entry));
    }

    #[test]
    fn test_filter_ai_message_matches() {
        let entry = HistoryEntry {
            index: 1,
            timestamp: SystemTime::now(),
            kind: EntryKind::AiMessage {
                content: "test".to_string(),
                source: "test".to_string(),
            },
        };
        assert!(EntryKindFilter::AiMessage.matches(&entry));
        assert!(!EntryKindFilter::Eval.matches(&entry));
    }

    #[test]
    fn test_filter_user_message_matches() {
        let entry = HistoryEntry {
            index: 1,
            timestamp: SystemTime::now(),
            kind: EntryKind::UserMessage {
                content: "test".to_string(),
            },
        };
        assert!(EntryKindFilter::UserMessage.matches(&entry));
        assert!(!EntryKindFilter::Command.matches(&entry));
    }

    #[test]
    fn test_filter_system_matches() {
        let entry = HistoryEntry {
            index: 1,
            timestamp: SystemTime::now(),
            kind: EntryKind::System {
                event: SystemEvent::ReplStarted,
            },
        };
        assert!(EntryKindFilter::System.matches(&entry));
        assert!(!EntryKindFilter::Eval.matches(&entry));
    }

    // ===================================================================
    // EntryKindFilter trait tests
    // ===================================================================

    #[test]
    fn test_filter_clone() {
        let filter = EntryKindFilter::Eval;
        let cloned = filter;
        assert_eq!(filter, cloned);
    }

    #[test]
    fn test_filter_copy() {
        let filter = EntryKindFilter::Command;
        let copied = filter;
        assert_eq!(filter, copied);
    }

    #[test]
    fn test_filter_equality() {
        assert_eq!(EntryKindFilter::Eval, EntryKindFilter::Eval);
        assert_ne!(EntryKindFilter::Eval, EntryKindFilter::Command);
    }

    #[test]
    fn test_filter_debug() {
        let debug = format!("{:?}", EntryKindFilter::Eval);
        assert!(debug.contains("Eval"));
    }

    // ===================================================================
    // HistoryEntry trait derive tests
    // ===================================================================

    #[test]
    fn test_history_entry_debug() {
        let entry = eval_entry(1, "test", None);
        let debug = format!("{:?}", entry);
        assert!(debug.contains("HistoryEntry"));
        assert!(debug.contains("Eval"));
    }

    #[test]
    fn test_history_entry_clone() {
        let entry = eval_entry(5, "(note c4 :q)", Some("(score ...)"));
        let cloned = entry.clone();
        assert_eq!(cloned.index(), 5);
        assert_eq!(cloned.text_content(), "(note c4 :q)");
    }

    // ===================================================================
    // Serialization round-trip tests
    // ===================================================================

    #[test]
    fn test_history_entry_serialize_eval() {
        let entry = eval_entry(1, "(note c4 :q)", Some("(score ...)"));
        let json = serde_json::to_string(&entry).unwrap();
        assert!(json.contains("\"type\":\"Eval\""));
        assert!(json.contains("(note c4 :q)"));
    }

    #[test]
    fn test_history_entry_serialize_command() {
        let entry = command_entry(2, "help", Some("Help text"));
        let json = serde_json::to_string(&entry).unwrap();
        assert!(json.contains("\"type\":\"Command\""));
        assert!(json.contains("help"));
    }

    #[test]
    fn test_history_entry_serialize_deserialize_roundtrip_eval() {
        let entry = eval_entry(10, "(score :title \"Test\")", Some("(score ...)"));
        let json = serde_json::to_string(&entry).unwrap();
        let restored: HistoryEntry = serde_json::from_str(&json).unwrap();

        assert_eq!(restored.index(), 10);
        assert_eq!(restored.text_content(), "(score :title \"Test\")");
        assert!(restored.is_eval());
    }

    #[test]
    fn test_history_entry_serialize_deserialize_roundtrip_command() {
        let entry = command_entry(3, "settings", Some("display: sexpr"));
        let json = serde_json::to_string(&entry).unwrap();
        let restored: HistoryEntry = serde_json::from_str(&json).unwrap();

        assert_eq!(restored.index(), 3);
        assert_eq!(restored.text_content(), "settings");
        assert!(restored.is_command());
    }

    #[test]
    fn test_history_entry_serialize_deserialize_roundtrip_system() {
        let entry = HistoryEntry {
            index: 1,
            timestamp: SystemTime::now(),
            kind: EntryKind::System {
                event: SystemEvent::SessionCreated {
                    name: "Test".to_string(),
                },
            },
        };
        let json = serde_json::to_string(&entry).unwrap();
        let restored: HistoryEntry = serde_json::from_str(&json).unwrap();

        assert_eq!(restored.index(), 1);
        assert!(matches!(restored.kind(), EntryKind::System { .. }));
    }

    #[test]
    fn test_history_entry_serialize_deserialize_roundtrip_ai_message() {
        let entry = HistoryEntry {
            index: 5,
            timestamp: SystemTime::now(),
            kind: EntryKind::AiMessage {
                content: "Hello".to_string(),
                source: "mcp".to_string(),
            },
        };
        let json = serde_json::to_string(&entry).unwrap();
        let restored: HistoryEntry = serde_json::from_str(&json).unwrap();

        assert_eq!(restored.index(), 5);
        if let EntryKind::AiMessage { content, source } = restored.kind() {
            assert_eq!(content, "Hello");
            assert_eq!(source, "mcp");
        } else {
            panic!("Expected AiMessage");
        }
    }

    #[test]
    fn test_history_entry_serialize_deserialize_roundtrip_user_message() {
        let entry = HistoryEntry {
            index: 6,
            timestamp: SystemTime::now(),
            kind: EntryKind::UserMessage {
                content: "What key?".to_string(),
            },
        };
        let json = serde_json::to_string(&entry).unwrap();
        let restored: HistoryEntry = serde_json::from_str(&json).unwrap();

        assert_eq!(restored.index(), 6);
        if let EntryKind::UserMessage { content } = restored.kind() {
            assert_eq!(content, "What key?");
        } else {
            panic!("Expected UserMessage");
        }
    }

    #[test]
    fn test_history_entry_timestamp_survives_roundtrip() {
        let entry = eval_entry(1, "test", None);
        let original_ts = entry.timestamp();

        let json = serde_json::to_string(&entry).unwrap();
        let restored: HistoryEntry = serde_json::from_str(&json).unwrap();

        // Timestamps should be close (within 1ms due to f64 precision)
        let original_dur = original_ts.duration_since(SystemTime::UNIX_EPOCH).unwrap();
        let restored_dur = restored
            .timestamp()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();

        let diff = original_dur.abs_diff(restored_dur);
        assert!(diff.as_millis() < 1, "Timestamp drift: {:?}", diff);
    }

    // ===================================================================
    // SystemEvent derive tests
    // ===================================================================

    #[test]
    fn test_system_event_debug() {
        let event = SystemEvent::ReplStarted;
        let debug = format!("{:?}", event);
        assert!(debug.contains("ReplStarted"));
    }

    #[test]
    fn test_system_event_clone() {
        let event = SystemEvent::SessionCreated {
            name: "test".to_string(),
        };
        let cloned = event.clone();
        assert_eq!(format!("{}", cloned), "Session 'test' created");
    }

    #[test]
    fn test_system_event_serialize_deserialize() {
        let event = SystemEvent::SessionSwitched {
            from: "old".to_string(),
            to: "new".to_string(),
        };
        let json = serde_json::to_string(&event).unwrap();
        let restored: SystemEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(format!("{}", restored), "Switched session: 'old' -> 'new'");
    }

    // ===================================================================
    // EntryKind derive tests
    // ===================================================================

    #[test]
    fn test_entry_kind_debug() {
        let kind = EntryKind::Eval {
            input: "test".to_string(),
            result: None,
            error: None,
        };
        let debug = format!("{:?}", kind);
        assert!(debug.contains("Eval"));
    }

    #[test]
    fn test_entry_kind_clone() {
        let kind = EntryKind::Command {
            raw: "help".to_string(),
            output: Some("text".to_string()),
        };
        let cloned = kind.clone();
        if let EntryKind::Command { raw, output } = &cloned {
            assert_eq!(raw, "help");
            assert_eq!(output.as_deref(), Some("text"));
        } else {
            panic!("Expected Command");
        }
    }

    #[test]
    fn test_history_entry_invalid_timestamp_is_serde_error() {
        let decode = |t: &str| {
            serde_json::from_str::<HistoryEntry>(&format!(
                r#"{{"index":1,"timestamp":{t},"kind":{{"type":"Command","raw":"help","output":null}}}}"#
            ))
        };
        for value in ["-1", "1e300", "1e19"] {
            assert!(decode(value).is_err(), "{value}");
        }
        assert_eq!(
            decode("1.5").unwrap().timestamp(),
            std::time::UNIX_EPOCH + std::time::Duration::from_millis(1500)
        );
    }
}
