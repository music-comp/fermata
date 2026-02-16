//! Session manager for the Fermata REPL.
//!
//! The [`SessionManager`] tracks all active sessions, manages the active
//! session pointer, and provides CRUD operations with automatic session ID
//! generation and uniqueness enforcement.

use std::collections::HashMap;

use super::error::{ReplError, ReplResult};
use super::session::{Session, SessionId, SessionSummary};

/// Manages all sessions and tracks the active one.
///
/// The `SessionManager` is the top-level owner of all `Session` instances.
/// It enforces session ID uniqueness and provides lookup, creation, listing,
/// and switching operations.
///
/// # Default Behavior
///
/// [`SessionManager::with_default_session`] (used by `Default`) creates a
/// manager with a single `session-1` session that is immediately active.
/// This ensures the user always has a session available without needing to
/// run `:session new`.
#[derive(Debug)]
pub struct SessionManager {
    /// All sessions, keyed by their ID.
    sessions: HashMap<SessionId, Session>,
    /// The ID of the currently active session, if any.
    active: Option<SessionId>,
    /// Counter for auto-generating session names.
    next_session_num: u64,
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::with_default_session()
    }
}

impl SessionManager {
    /// Create an empty manager with no sessions.
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
            active: None,
            next_session_num: 1,
        }
    }

    /// Create a manager with a default `session-1` session that is active.
    pub fn with_default_session() -> Self {
        let mut mgr = Self::new();
        mgr.create(None);
        mgr
    }

    /// Create a new session, make it active, and return its ID.
    ///
    /// - If `name` is `Some("Bach Chorale")`, the slug is `"bach-chorale"`.
    /// - If `name` is `None`, an auto-name like `"Session 1"` is generated
    ///   with slug `"session-1"`.
    /// - If the generated slug already exists, a numeric suffix is appended:
    ///   `"bach-chorale"` becomes `"bach-chorale-2"`, then `"bach-chorale-3"`, etc.
    pub fn create(&mut self, name: Option<&str>) -> SessionId {
        let (display_name, base_slug) = match name {
            Some(n) => (n.to_string(), slugify(n)),
            None => {
                let num = self.next_session_num;
                self.next_session_num += 1;
                (format!("Session {}", num), format!("session-{}", num))
            }
        };

        let slug = self.unique_slug(&base_slug);
        let id = SessionId::new(slug);
        let session = Session::new(id.clone(), display_name);
        self.sessions.insert(id.clone(), session);
        self.active = Some(id.clone());
        id
    }

    /// Switch the active session to the one with the given ID string.
    ///
    /// # Errors
    ///
    /// Returns `ReplError::Message` if no session with that ID exists.
    pub fn switch(&mut self, id: &str) -> ReplResult<()> {
        let session_id = SessionId::new(id);
        if self.sessions.contains_key(&session_id) {
            self.active = Some(session_id);
            Ok(())
        } else {
            Err(ReplError::message(format!("No session with ID '{}'", id)))
        }
    }

    /// Get a reference to the active session.
    pub fn active(&self) -> Option<&Session> {
        self.active.as_ref().and_then(|id| self.sessions.get(id))
    }

    /// Get a mutable reference to the active session.
    pub fn active_mut(&mut self) -> Option<&mut Session> {
        // Work around borrow checker: clone the key to avoid borrowing
        // self.active while also borrowing self.sessions mutably.
        let id = self.active.clone()?;
        self.sessions.get_mut(&id)
    }

    /// Look up a session by ID string.
    pub fn get(&self, id: &str) -> Option<&Session> {
        let session_id = SessionId::new(id);
        self.sessions.get(&session_id)
    }

    /// List all sessions as summaries, sorted by creation time.
    ///
    /// The `is_active` field is set to `true` for the active session.
    pub fn list(&self) -> Vec<SessionSummary> {
        let mut summaries: Vec<_> = self
            .sessions
            .values()
            .map(|s| {
                let mut summary = s.summary();
                if let Some(active_id) = &self.active {
                    summary.is_active = s.id() == active_id;
                }
                summary
            })
            .collect();

        // Sort by creation time (earliest first)
        summaries.sort_by_key(|s| {
            self.sessions
                .get(&s.id)
                .map(|sess| sess.metadata().created())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
        });

        summaries
    }

    /// Get the active session's ID, if any.
    pub fn active_id(&self) -> Option<&SessionId> {
        self.active.as_ref()
    }

    /// Get the number of sessions.
    pub fn count(&self) -> usize {
        self.sessions.len()
    }

    /// Generate a unique slug by appending a numeric suffix if needed.
    fn unique_slug(&self, base: &str) -> String {
        let base_id = SessionId::new(base);
        if !self.sessions.contains_key(&base_id) {
            return base.to_string();
        }

        let mut suffix = 2u64;
        loop {
            let candidate = format!("{}-{}", base, suffix);
            let candidate_id = SessionId::new(&candidate);
            if !self.sessions.contains_key(&candidate_id) {
                return candidate;
            }
            suffix += 1;
        }
    }
}

/// Convert a human-readable name to a URL-friendly slug.
///
/// - Lowercases the input
/// - Replaces whitespace and underscores with hyphens
/// - Removes characters that are not alphanumeric or hyphens
/// - Collapses consecutive hyphens
/// - Trims leading/trailing hyphens
/// - Falls back to `"session"` if the result would be empty
fn slugify(name: &str) -> String {
    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();

    // Collapse consecutive hyphens and trim
    let mut result = String::with_capacity(slug.len());
    let mut prev_hyphen = false;
    for c in slug.chars() {
        if c == '-' {
            if !prev_hyphen {
                result.push('-');
            }
            prev_hyphen = true;
        } else {
            result.push(c);
            prev_hyphen = false;
        }
    }

    let trimmed = result.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "session".to_string()
    } else {
        trimmed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ===================================================================
    // slugify tests
    // ===================================================================

    #[test]
    fn test_slugify_simple_name() {
        assert_eq!(slugify("Bach Chorale"), "bach-chorale");
    }

    #[test]
    fn test_slugify_already_slug() {
        assert_eq!(slugify("my-session"), "my-session");
    }

    #[test]
    fn test_slugify_uppercase() {
        assert_eq!(slugify("MY SESSION"), "my-session");
    }

    #[test]
    fn test_slugify_underscores() {
        assert_eq!(slugify("my_session_name"), "my-session-name");
    }

    #[test]
    fn test_slugify_special_chars() {
        assert_eq!(slugify("Bach's Chorale #1"), "bach-s-chorale-1");
    }

    #[test]
    fn test_slugify_multiple_spaces() {
        assert_eq!(slugify("hello   world"), "hello-world");
    }

    #[test]
    fn test_slugify_leading_trailing_spaces() {
        assert_eq!(slugify("  hello  "), "hello");
    }

    #[test]
    fn test_slugify_empty_string() {
        assert_eq!(slugify(""), "session");
    }

    #[test]
    fn test_slugify_only_special_chars() {
        assert_eq!(slugify("@#$%"), "session");
    }

    #[test]
    fn test_slugify_numbers() {
        assert_eq!(slugify("Session 42"), "session-42");
    }

    #[test]
    fn test_slugify_mixed_case_numbers() {
        assert_eq!(slugify("My Score 2026"), "my-score-2026");
    }

    // ===================================================================
    // SessionManager::new tests
    // ===================================================================

    #[test]
    fn test_manager_new_empty() {
        let mgr = SessionManager::new();
        assert_eq!(mgr.count(), 0);
        assert!(mgr.active().is_none());
        assert!(mgr.active_id().is_none());
    }

    // ===================================================================
    // SessionManager::with_default_session tests
    // ===================================================================

    #[test]
    fn test_manager_with_default_session_creates_one() {
        let mgr = SessionManager::with_default_session();
        assert_eq!(mgr.count(), 1);
    }

    #[test]
    fn test_manager_with_default_session_has_active() {
        let mgr = SessionManager::with_default_session();
        assert!(mgr.active().is_some());
    }

    #[test]
    fn test_manager_with_default_session_id_is_session_1() {
        let mgr = SessionManager::with_default_session();
        let id = mgr.active_id().unwrap();
        assert_eq!(id.as_ref(), "session-1");
    }

    #[test]
    fn test_manager_with_default_session_name_is_session_1() {
        let mgr = SessionManager::with_default_session();
        let session = mgr.active().unwrap();
        assert_eq!(session.name(), "Session 1");
    }

    #[test]
    fn test_manager_default_trait_matches_with_default_session() {
        let mgr = SessionManager::default();
        assert_eq!(mgr.count(), 1);
        assert_eq!(mgr.active_id().unwrap().as_ref(), "session-1");
    }

    // ===================================================================
    // SessionManager::create tests
    // ===================================================================

    #[test]
    fn test_manager_create_named_session() {
        let mut mgr = SessionManager::new();
        let id = mgr.create(Some("Bach Chorale"));
        assert_eq!(id.as_ref(), "bach-chorale");
        assert_eq!(mgr.count(), 1);
    }

    #[test]
    fn test_manager_create_named_session_becomes_active() {
        let mut mgr = SessionManager::new();
        let id = mgr.create(Some("Test"));
        assert_eq!(mgr.active_id(), Some(&id));
    }

    #[test]
    fn test_manager_create_auto_named_session() {
        let mut mgr = SessionManager::new();
        let id = mgr.create(None);
        assert_eq!(id.as_ref(), "session-1");
        assert_eq!(mgr.active().unwrap().name(), "Session 1");
    }

    #[test]
    fn test_manager_create_auto_increments() {
        let mut mgr = SessionManager::new();
        let id1 = mgr.create(None);
        let id2 = mgr.create(None);
        assert_eq!(id1.as_ref(), "session-1");
        assert_eq!(id2.as_ref(), "session-2");
        assert_eq!(mgr.count(), 2);
    }

    #[test]
    fn test_manager_create_duplicate_name_gets_suffix() {
        let mut mgr = SessionManager::new();
        let id1 = mgr.create(Some("test"));
        let id2 = mgr.create(Some("test"));
        assert_eq!(id1.as_ref(), "test");
        assert_eq!(id2.as_ref(), "test-2");
    }

    #[test]
    fn test_manager_create_triple_duplicate_name() {
        let mut mgr = SessionManager::new();
        let id1 = mgr.create(Some("test"));
        let id2 = mgr.create(Some("test"));
        let id3 = mgr.create(Some("test"));
        assert_eq!(id1.as_ref(), "test");
        assert_eq!(id2.as_ref(), "test-2");
        assert_eq!(id3.as_ref(), "test-3");
    }

    #[test]
    fn test_manager_create_makes_new_active() {
        let mut mgr = SessionManager::new();
        let id1 = mgr.create(Some("first"));
        let id2 = mgr.create(Some("second"));
        assert_ne!(mgr.active_id(), Some(&id1));
        assert_eq!(mgr.active_id(), Some(&id2));
    }

    // ===================================================================
    // SessionManager::switch tests
    // ===================================================================

    #[test]
    fn test_manager_switch_success() {
        let mut mgr = SessionManager::new();
        let id1 = mgr.create(Some("first"));
        mgr.create(Some("second"));

        mgr.switch("first").unwrap();
        assert_eq!(mgr.active_id(), Some(&id1));
    }

    #[test]
    fn test_manager_switch_preserves_state() {
        let mut mgr = SessionManager::new();
        mgr.create(Some("first"));
        mgr.active_mut()
            .unwrap()
            .set_display_mode(super::super::session::DisplayMode::Png);
        mgr.create(Some("second"));

        // Switch back to first and verify state is preserved
        mgr.switch("first").unwrap();
        assert_eq!(
            mgr.active().unwrap().display_mode(),
            super::super::session::DisplayMode::Png
        );
    }

    #[test]
    fn test_manager_switch_nonexistent_returns_error() {
        let mut mgr = SessionManager::with_default_session();
        let result = mgr.switch("nonexistent");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("nonexistent"));
    }

    // ===================================================================
    // SessionManager::get tests
    // ===================================================================

    #[test]
    fn test_manager_get_existing() {
        let mut mgr = SessionManager::new();
        mgr.create(Some("my-test"));
        let session = mgr.get("my-test");
        assert!(session.is_some());
        assert_eq!(session.unwrap().name(), "my-test");
    }

    #[test]
    fn test_manager_get_nonexistent() {
        let mgr = SessionManager::new();
        assert!(mgr.get("nope").is_none());
    }

    // ===================================================================
    // SessionManager::list tests
    // ===================================================================

    #[test]
    fn test_manager_list_empty() {
        let mgr = SessionManager::new();
        assert!(mgr.list().is_empty());
    }

    #[test]
    fn test_manager_list_single() {
        let mgr = SessionManager::with_default_session();
        let list = mgr.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id.as_ref(), "session-1");
        assert!(list[0].is_active);
    }

    #[test]
    fn test_manager_list_multiple_marks_active() {
        let mut mgr = SessionManager::new();
        mgr.create(Some("first"));
        mgr.create(Some("second"));

        let list = mgr.list();
        assert_eq!(list.len(), 2);

        // second should be active (it was created last)
        let active_count = list.iter().filter(|s| s.is_active).count();
        assert_eq!(active_count, 1);

        let active = list.iter().find(|s| s.is_active).unwrap();
        assert_eq!(active.id.as_ref(), "second");
    }

    #[test]
    fn test_manager_list_sorted_by_creation() {
        let mut mgr = SessionManager::new();
        mgr.create(Some("alpha"));
        // Small delay to ensure different creation times
        std::thread::sleep(std::time::Duration::from_millis(5));
        mgr.create(Some("beta"));

        let list = mgr.list();
        assert_eq!(list[0].id.as_ref(), "alpha");
        assert_eq!(list[1].id.as_ref(), "beta");
    }

    // ===================================================================
    // SessionManager::active / active_mut tests
    // ===================================================================

    #[test]
    fn test_manager_active_none_when_empty() {
        let mgr = SessionManager::new();
        assert!(mgr.active().is_none());
    }

    #[test]
    fn test_manager_active_mut_none_when_empty() {
        let mut mgr = SessionManager::new();
        assert!(mgr.active_mut().is_none());
    }

    #[test]
    fn test_manager_active_returns_correct_session() {
        let mut mgr = SessionManager::new();
        mgr.create(Some("target"));
        let session = mgr.active().unwrap();
        assert_eq!(session.name(), "target");
    }

    #[test]
    fn test_manager_active_mut_allows_modification() {
        let mut mgr = SessionManager::with_default_session();
        mgr.active_mut()
            .unwrap()
            .set_display_mode(super::super::session::DisplayMode::MusicXml);
        assert_eq!(
            mgr.active().unwrap().display_mode(),
            super::super::session::DisplayMode::MusicXml
        );
    }

    // ===================================================================
    // SessionManager::count tests
    // ===================================================================

    #[test]
    fn test_manager_count_starts_at_zero() {
        let mgr = SessionManager::new();
        assert_eq!(mgr.count(), 0);
    }

    #[test]
    fn test_manager_count_increments_with_create() {
        let mut mgr = SessionManager::new();
        assert_eq!(mgr.count(), 0);
        mgr.create(None);
        assert_eq!(mgr.count(), 1);
        mgr.create(None);
        assert_eq!(mgr.count(), 2);
    }

    // ===================================================================
    // unique_slug tests
    // ===================================================================

    #[test]
    fn test_unique_slug_no_conflict() {
        let mgr = SessionManager::new();
        assert_eq!(mgr.unique_slug("test"), "test");
    }

    #[test]
    fn test_unique_slug_with_conflict() {
        let mut mgr = SessionManager::new();
        mgr.create(Some("test"));
        assert_eq!(mgr.unique_slug("test"), "test-2");
    }

    #[test]
    fn test_unique_slug_with_multiple_conflicts() {
        let mut mgr = SessionManager::new();
        mgr.create(Some("test"));
        mgr.create(Some("test")); // creates test-2
        assert_eq!(mgr.unique_slug("test"), "test-3");
    }

    // ===================================================================
    // Debug trait test
    // ===================================================================

    #[test]
    fn test_manager_debug() {
        let mgr = SessionManager::with_default_session();
        let debug = format!("{:?}", mgr);
        assert!(debug.contains("SessionManager"));
        assert!(debug.contains("session-1"));
    }

    // ===================================================================
    // Integration-style tests
    // ===================================================================

    #[test]
    fn test_manager_full_workflow() {
        let mut mgr = SessionManager::with_default_session();
        assert_eq!(mgr.count(), 1);

        // Create a named session
        let bach_id = mgr.create(Some("Bach Chorale"));
        assert_eq!(bach_id.as_ref(), "bach-chorale");
        assert_eq!(mgr.count(), 2);

        // Modify the active session
        mgr.active_mut()
            .unwrap()
            .set_display_mode(super::super::session::DisplayMode::MusicXml);

        // Switch back to session-1
        mgr.switch("session-1").unwrap();
        assert_eq!(
            mgr.active().unwrap().display_mode(),
            super::super::session::DisplayMode::Sexpr
        );

        // Switch back to bach-chorale and verify state
        mgr.switch("bach-chorale").unwrap();
        assert_eq!(
            mgr.active().unwrap().display_mode(),
            super::super::session::DisplayMode::MusicXml
        );

        // List sessions
        let list = mgr.list();
        assert_eq!(list.len(), 2);
        let active = list.iter().find(|s| s.is_active).unwrap();
        assert_eq!(active.id.as_ref(), "bach-chorale");
    }
}
