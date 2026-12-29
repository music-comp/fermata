//! Custom prompt for the Fermata REPL.

use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use nu_ansi_term::Color;
use reedline::{Prompt, PromptEditMode, PromptHistorySearch, PromptHistorySearchStatus};

/// Continuation prompt for multi-line input.
const CONTINUATION_PROMPT: &str = "    ───▷  ";

/// Custom prompt for the Fermata REPL.
///
/// Displays the active session name and a line number that increments with
/// each prompt, with optional colors:
/// - Session name: cyan
/// - Number: yellow
/// - Bracket (❱): dark green
///
/// Full prompt format: ` 𝄐 [session-name] [n] ❱ `
#[derive(Debug)]
pub struct FermataPrompt {
    /// Line counter (increments with each prompt display).
    counter: AtomicUsize,
    /// Whether to use colors.
    use_colors: bool,
    /// The active session name, shared with the Repl via `Arc<Mutex<String>>`.
    session_name: Arc<Mutex<String>>,
}

impl Default for FermataPrompt {
    fn default() -> Self {
        Self::new(true)
    }
}

impl FermataPrompt {
    /// Create a new Fermata prompt.
    pub fn new(use_colors: bool) -> Self {
        Self {
            counter: AtomicUsize::new(1),
            use_colors,
            session_name: Arc::new(Mutex::new(String::new())),
        }
    }

    /// Update the displayed session name.
    ///
    /// This locks the internal mutex briefly to update the name. It is
    /// called by the REPL loop when the active session changes.
    pub fn set_session_name(&self, name: &str) {
        if let Ok(mut guard) = self.session_name.lock() {
            *guard = name.to_string();
        }
    }

    /// Get a cloneable handle to the session name for sharing with the Repl.
    pub fn session_name_handle(&self) -> Arc<Mutex<String>> {
        Arc::clone(&self.session_name)
    }

    /// Get the current line number (does not increment).
    fn line_number(&self) -> usize {
        self.counter.load(Ordering::Relaxed)
    }

    /// Get the current session name.
    fn current_session_name(&self) -> String {
        match self.session_name.lock() {
            Ok(guard) => guard.clone(),
            Err(_) => String::new(),
        }
    }

    /// Increment the line counter. Call this after a complete input is submitted.
    pub fn increment(&self) {
        self.counter.fetch_add(1, Ordering::Relaxed);
    }

    /// Set the counter to a specific value for session synchronization.
    ///
    /// Called after `push_history` advances `session.next_index` so that the
    /// prompt number matches the index that the next history entry will receive.
    pub fn set_counter(&self, value: usize) {
        self.counter.store(value, Ordering::Relaxed);
    }
}

impl Prompt for FermataPrompt {
    fn render_prompt_left(&self) -> Cow<'_, str> {
        let n = self.line_number();
        let session_name = self.current_session_name();

        if self.use_colors {
            let name_part = Color::Cyan.paint(&session_name);
            let number = Color::Yellow.paint(format!("{}", n));
            let bracket = Color::Green.paint("❱");
            Cow::Owned(format!(" 𝄐 [{}] [{}] {} ", name_part, number, bracket))
        } else {
            Cow::Owned(format!(" 𝄐 [{}] [{}] ❱ ", session_name, n))
        }
    }

    fn render_prompt_right(&self) -> Cow<'_, str> {
        Cow::Borrowed("")
    }

    fn render_prompt_indicator(&self, _mode: PromptEditMode) -> Cow<'_, str> {
        Cow::Borrowed("")
    }

    fn render_prompt_multiline_indicator(&self) -> Cow<'_, str> {
        Cow::Borrowed(CONTINUATION_PROMPT)
    }

    fn render_prompt_history_search_indicator(
        &self,
        history_search: PromptHistorySearch,
    ) -> Cow<'_, str> {
        let prefix = match history_search.status {
            PromptHistorySearchStatus::Passing => "",
            PromptHistorySearchStatus::Failing => "failing ",
        };
        Cow::Owned(format!(
            "({}reverse-search: {}) ",
            prefix, history_search.term
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_new_default_session_name_empty() {
        let prompt = FermataPrompt::new(false);
        let name = prompt.current_session_name();
        assert!(name.is_empty());
    }

    #[test]
    fn test_prompt_new_contains_line_number() {
        let prompt = FermataPrompt::new(false);
        let left = prompt.render_prompt_left();
        assert!(left.contains("[1]"));
    }

    #[test]
    fn test_prompt_default_uses_colors() {
        let prompt = FermataPrompt::default();
        assert!(prompt.use_colors);
    }

    #[test]
    fn test_prompt_set_session_name() {
        let prompt = FermataPrompt::new(false);
        prompt.set_session_name("bach-chorale");
        let left = prompt.render_prompt_left();
        assert!(left.contains("bach-chorale"));
    }

    #[test]
    fn test_prompt_session_name_handle_returns_shared_arc() {
        let prompt = FermataPrompt::new(false);
        let handle = prompt.session_name_handle();

        // Updating via the handle should be visible in the prompt
        {
            let mut guard = handle.lock().unwrap();
            *guard = "my-session".to_string();
        }
        let left = prompt.render_prompt_left();
        assert!(left.contains("my-session"));
    }

    #[test]
    fn test_prompt_format_includes_session_name_and_number() {
        let prompt = FermataPrompt::new(false);
        prompt.set_session_name("test-session");
        let left = prompt.render_prompt_left();
        // Format: " 𝄐 [session-name] [n] ❱ "
        assert!(left.contains("[test-session]"));
        assert!(left.contains("[1]"));
        assert!(left.contains("❱"));
    }

    #[test]
    fn test_prompt_counter_stable_without_increment() {
        let prompt = FermataPrompt::new(false);
        prompt.set_session_name("s");
        // Multiple renders should show the same number
        let first = prompt.render_prompt_left();
        let second = prompt.render_prompt_left();
        let third = prompt.render_prompt_left();

        assert!(first.contains("[1]"));
        assert!(second.contains("[1]"));
        assert!(third.contains("[1]"));
    }

    #[test]
    fn test_prompt_counter_increments_on_call() {
        let prompt = FermataPrompt::new(false);
        prompt.set_session_name("s");

        assert!(prompt.render_prompt_left().contains("[1]"));
        prompt.increment();
        assert!(prompt.render_prompt_left().contains("[2]"));
        prompt.increment();
        assert!(prompt.render_prompt_left().contains("[3]"));
    }

    #[test]
    fn test_prompt_with_colors_has_ansi_codes() {
        let prompt = FermataPrompt::new(true);
        prompt.set_session_name("test");
        let left = prompt.render_prompt_left();
        // Should contain ANSI escape codes
        assert!(left.contains("\x1b["));
    }

    #[test]
    fn test_prompt_without_colors_has_no_ansi() {
        let prompt = FermataPrompt::new(false);
        prompt.set_session_name("test");
        let left = prompt.render_prompt_left();
        // Should NOT contain ANSI escape codes
        assert!(!left.contains("\x1b["));
        assert!(left.contains("❱"));
    }

    #[test]
    fn test_prompt_right_empty() {
        let prompt = FermataPrompt::new(false);
        assert_eq!(prompt.render_prompt_right(), "");
    }

    #[test]
    fn test_prompt_multiline_indicator() {
        let prompt = FermataPrompt::new(false);
        assert_eq!(
            prompt.render_prompt_multiline_indicator(),
            CONTINUATION_PROMPT
        );
    }

    #[test]
    fn test_prompt_indicator() {
        let prompt = FermataPrompt::new(false);
        assert_eq!(prompt.render_prompt_indicator(PromptEditMode::Default), "");
    }

    #[test]
    fn test_prompt_history_search_passing() {
        let prompt = FermataPrompt::new(false);
        let search = PromptHistorySearch {
            status: PromptHistorySearchStatus::Passing,
            term: "test".to_string(),
        };
        let result = prompt.render_prompt_history_search_indicator(search);
        assert!(result.contains("reverse-search"));
        assert!(result.contains("test"));
        assert!(!result.contains("failing"));
    }

    #[test]
    fn test_prompt_history_search_failing() {
        let prompt = FermataPrompt::new(false);
        let search = PromptHistorySearch {
            status: PromptHistorySearchStatus::Failing,
            term: "xyz".to_string(),
        };
        let result = prompt.render_prompt_history_search_indicator(search);
        assert!(result.contains("failing"));
        assert!(result.contains("xyz"));
    }

    #[test]
    fn test_prompt_debug() {
        let prompt = FermataPrompt::new(false);
        let debug_str = format!("{:?}", prompt);
        assert!(debug_str.contains("FermataPrompt"));
    }

    #[test]
    fn test_prompt_set_session_name_updates_display() {
        let prompt = FermataPrompt::new(false);
        prompt.set_session_name("alpha");
        let left1 = prompt.render_prompt_left();
        assert!(left1.contains("[alpha]"));

        prompt.set_session_name("beta");
        let left2 = prompt.render_prompt_left();
        assert!(left2.contains("[beta]"));
        assert!(!left2.contains("[alpha]"));
    }

    #[test]
    fn test_prompt_current_session_name_returns_set_value() {
        let prompt = FermataPrompt::new(false);
        assert!(prompt.current_session_name().is_empty());

        prompt.set_session_name("my-session");
        assert_eq!(prompt.current_session_name(), "my-session");
    }

    #[test]
    fn test_prompt_set_counter() {
        let prompt = FermataPrompt::new(false);
        prompt.set_session_name("s");

        assert!(prompt.render_prompt_left().contains("[1]"));

        prompt.set_counter(42);
        assert!(prompt.render_prompt_left().contains("[42]"));
    }

    #[test]
    fn test_prompt_set_counter_zero() {
        let prompt = FermataPrompt::new(false);
        prompt.set_session_name("s");
        prompt.set_counter(0);
        assert!(prompt.render_prompt_left().contains("[0]"));
    }

    #[test]
    fn test_prompt_set_counter_then_increment() {
        let prompt = FermataPrompt::new(false);
        prompt.set_session_name("s");
        prompt.set_counter(10);
        prompt.increment();
        assert!(prompt.render_prompt_left().contains("[11]"));
    }
}
