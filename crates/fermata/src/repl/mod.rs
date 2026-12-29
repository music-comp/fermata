//! Fermata REPL - Interactive read-eval-print loop.
//!
//! The REPL provides an interactive environment for evaluating Fermata
//! expressions and building musical scores incrementally.
//!
//! # Input Types
//!
//! - **Expressions**: S-expressions starting with `(` are evaluated as Fermata notation
//! - **Commands**: Lines starting with `:` are REPL commands (`:help`, `:quit`)
//! - **Chat**: Lines starting with `/` are chat messages (stub for Claude integration)
//!
//! # Example Session
//!
//! ```text
//! fermata> (score :title "Test")
//! (score ...)
//! fermata> :help
//! ...
//! fermata> :quit
//! ```

pub mod commands;
pub mod config;
pub mod display;
pub mod env;
pub mod error;
pub mod highlighter;
pub mod history;
pub mod input;
pub mod manager;
pub mod prompt;
pub mod query;
#[cfg(feature = "render")]
pub mod render;
pub mod session;
pub mod validator;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use reedline::{FileBackedHistory, Reedline, Signal};

use crate::lang::compile;
use crate::sexpr::parser::parse as parse_sexpr;
use crate::sexpr::{Sexpr, print_sexpr};

pub use error::{ReplError, ReplResult};
pub use history::{EntryKind, EntryKindFilter, HistoryEntry, SystemEvent};
pub use input::{ChatKind, InputKind};
pub use query::{HistoryQuery, ParseDurationError};
pub use session::{
    DisplayMode, HistoryValue, RenderOptions, Session, SessionId, SessionMetadata, SessionSummary,
};

use commands::CommandResult;
use config::ReplConfig;
use display::{format_banner, format_chat_stub, format_compile_error, format_result_for_mode};
use input::classify;
use manager::SessionManager;
use prompt::FermataPrompt;
use validator::FermataValidator;

/// The Fermata REPL.
pub struct Repl {
    /// The reedline editor instance.
    editor: Reedline,
    /// Whether colors are enabled.
    use_colors: bool,
    /// Session manager (tracks all sessions, active session).
    sessions: SessionManager,
    /// Configuration
    config: ReplConfig,
    /// Shared handle to the prompt's session name (for updating on session switch).
    prompt_session_name: Arc<Mutex<String>>,
}

impl Repl {
    /// Create a new REPL instance.
    ///
    /// # Errors
    ///
    /// Returns an error if the history file cannot be created.
    pub fn new(use_colors: bool) -> ReplResult<Self> {
        let editor = Self::create_editor(use_colors)?;
        let config = ReplConfig::load()?;
        let sessions = SessionManager::with_default_session();
        let initial_name = sessions
            .active()
            .map(|s| s.name().to_string())
            .unwrap_or_default();
        Ok(Self {
            editor,
            use_colors,
            sessions,
            config,
            prompt_session_name: Arc::new(Mutex::new(initial_name)),
        })
    }

    /// Get the session manager.
    pub fn sessions(&self) -> &SessionManager {
        &self.sessions
    }

    /// Get a mutable reference to the session manager.
    pub fn sessions_mut(&mut self) -> &mut SessionManager {
        &mut self.sessions
    }

    /// Create the reedline editor with history, validation, and syntax highlighting.
    fn create_editor(use_colors: bool) -> ReplResult<Reedline> {
        // Set up history file
        let history_path = Self::history_path()?;

        // Ensure parent directory exists
        if let Some(parent) = history_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let history = Box::new(
            FileBackedHistory::with_file(1000, history_path)
                .map_err(|e| ReplError::reedline(e.to_string()))?,
        );

        let editor = Reedline::create()
            .with_validator(Box::new(FermataValidator::new()))
            .with_highlighter(Box::new(highlighter::FermataHighlighter::new(use_colors)))
            .with_history(history);

        Ok(editor)
    }

    /// Get the history file path.
    fn history_path() -> ReplResult<PathBuf> {
        let data_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
        Ok(data_dir.join("fermata").join("repl_history"))
    }

    /// Run the REPL loop until quit or EOF.
    ///
    /// # Errors
    ///
    /// Returns an error if there's an unrecoverable I/O error.
    pub fn run(&mut self) -> ReplResult<()> {
        // Print banner
        self.print_banner();

        // Flush stdout and stderr before reedline takes over terminal
        use std::io::Write;
        let _ = std::io::stdout().flush();
        let _ = std::io::stderr().flush();

        let prompt = FermataPrompt::new(self.use_colors);

        // Initialize the prompt session name from the active session
        if let Some(session) = self.sessions.active() {
            prompt.set_session_name(session.name());
        }

        // Store the handle so handle_command can update the prompt session name
        self.prompt_session_name = prompt.session_name_handle();

        loop {
            match self.editor.read_line(&prompt) {
                Ok(Signal::Success(line)) => {
                    let should_exit = self.handle_input(&line)?;
                    // Sync prompt counter with session's next_index
                    if let Some(session) = self.sessions.active() {
                        prompt.set_counter(session.next_index() as usize);
                    }
                    if should_exit {
                        break;
                    }
                }
                Ok(Signal::CtrlC) => {
                    // Clear current input, continue
                    println!("^C");
                }
                Ok(Signal::CtrlD) => {
                    // Exit
                    println!();
                    break;
                }
                Err(e) => {
                    return Err(ReplError::reedline(e.to_string()));
                }
            }
        }

        Ok(())
    }

    /// Handle a complete input line.
    ///
    /// Returns `true` if the REPL should exit.
    fn handle_input(&mut self, line: &str) -> ReplResult<bool> {
        match classify(line) {
            InputKind::Empty => {
                // Just re-prompt
                Ok(false)
            }
            InputKind::Expression(expr) => {
                self.eval_expression(&expr);
                Ok(false)
            }
            InputKind::Command(cmd) => {
                let use_colors = self.use_colors;
                self.handle_command(&cmd, use_colors)
            }
            InputKind::Chat(chat) => {
                self.handle_chat(&chat);
                Ok(false)
            }
        }
    }

    /// Evaluate a Fermata expression and display the result.
    fn eval_expression(&mut self, source: &str) {
        // A public caller may have replaced the manager after startup.
        let Some(session) = self.sessions.active_mut() else {
            println!(
                "{}",
                display::format_warning("No active session.", self.use_colors)
            );
            return;
        };

        // Step 1: Parse the source to get the Sexpr
        let sexpr = match parse_sexpr(source) {
            Ok(s) => s,
            Err(e) => {
                // Record the parse error in history
                let error_str = format_compile_error(&e.into(), self.use_colors);
                session.push_history(history::EntryKind::Eval {
                    input: source.to_string(),
                    result: None,
                    error: Some(error_str.clone()),
                });
                println!("{}", error_str);
                return;
            }
        };

        // Step 2: Check if it's a bare history symbol
        if let Sexpr::Symbol(sym) = &sexpr {
            if Session::is_history_symbol(sym) {
                self.display_history_value(sym);
                return;
            }
        }

        // Step 3: Compile the expression
        match compile(source) {
            Ok(score) => {
                // Store in Lisp-style history (existing)
                session.push_expression(sexpr);
                session.push_result(score.clone());
                *session.score_mut() = score;

                // Format the display string
                let mode = session.display_mode();
                let options = session.render_options();
                let display_str =
                    format_result_for_mode(session.score(), mode, self.use_colors, &options);

                // Record in indexed history (new)
                session.push_history(history::EntryKind::Eval {
                    input: source.to_string(),
                    result: display_str.clone(),
                    error: None,
                });

                // Display the result
                if let Some(output) = display_str {
                    println!("{}", output);
                }
            }
            Err(e) => {
                let error_str = format_compile_error(&e, self.use_colors);

                // Record the error in indexed history (new)
                session.push_history(history::EntryKind::Eval {
                    input: source.to_string(),
                    result: None,
                    error: Some(error_str.clone()),
                });

                println!("{}", error_str);
            }
        }
    }

    /// Display a history value (*, **, ***, +, ++, +++)
    fn display_history_value(&self, symbol: &str) {
        let Some(session) = self.sessions.active() else {
            return;
        };

        match session.get_history_value(symbol) {
            Some(HistoryValue::Result(score)) => {
                // Display result based on current display mode
                let mode = session.display_mode();
                let options = session.render_options();
                if let Some(output) =
                    format_result_for_mode(&score, mode, self.use_colors, &options)
                {
                    println!("{}", output);
                }
            }
            Some(HistoryValue::Expression(sexpr)) => {
                // Expressions are always displayed as S-expressions (they ARE data)
                let output = print_sexpr(&sexpr);
                if self.use_colors {
                    use owo_colors::OwoColorize;
                    println!("{}", output.cyan());
                } else {
                    println!("{}", output);
                }
            }
            None => {
                let msg = format!("No value for '{}' (history is empty)", symbol);
                println!("{}", display::format_warning(&msg, self.use_colors));
            }
        }
    }

    /// Handle a REPL command.
    ///
    /// Returns `true` if the REPL should exit.
    fn handle_command(&mut self, cmd: &str, use_colors: bool) -> ReplResult<bool> {
        let result = match commands::dispatch(cmd, &mut self.sessions, use_colors) {
            Ok(result) => result,
            Err(ReplError::Message(message)) => {
                CommandResult::Output(display::format_warning(&message, use_colors))
            }
            Err(error) => return Err(error),
        };

        let (output_text, should_exit) = match &result {
            CommandResult::Continue => (None, false),
            CommandResult::Exit => (None, true),
            CommandResult::Output(msg) => {
                println!("{}", msg);
                (Some(msg.clone()), false)
            }
            CommandResult::DisplayModeChanged(mode) => {
                let msg = format!("Display mode set to: {}", mode.name());
                println!("{}", display::format_info(&msg, use_colors));
                (Some(msg), false)
            }
            CommandResult::ShowBanner => {
                self.print_banner();
                (None, false)
            }
            CommandResult::SessionChanged => {
                // Update the prompt's session name to reflect the new active session
                if let Some(session) = self.sessions.active() {
                    let name = session.name().to_string();
                    if let Ok(mut guard) = self.prompt_session_name.lock() {
                        *guard = name;
                    }
                }
                (None, false)
            }
        };

        // Record in history (except quit)
        if !should_exit {
            if let Some(session) = self.sessions.active_mut() {
                session.push_history(history::EntryKind::Command {
                    raw: cmd.to_string(),
                    output: output_text,
                });
            }
        }

        Ok(should_exit)
    }

    /// Print the banner.
    fn print_banner(&self) {
        let banner_text = self.config.banner_text();
        println!("{}", format_banner(&banner_text, self.use_colors));
    }

    /// Handle a chat message (stub for Phase 6b).
    fn handle_chat(&self, chat: &ChatKind) {
        let (kind, message) = match chat {
            ChatKind::Say(msg) => ("say", msg.as_str()),
            ChatKind::Emote(msg) => ("emote", msg.as_str()),
        };

        // For now, just acknowledge the chat
        println!("{}", format_chat_stub(kind, message, self.use_colors));
        println!(
            "{}",
            display::format_info("(Chat integration coming in Phase 6b)", self.use_colors)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_history_path() {
        let path = Repl::history_path().unwrap();
        assert!(path.ends_with("repl_history"));
        assert!(path.to_string_lossy().contains("fermata"));
    }

    #[test]
    fn test_classify_reexport() {
        // Verify classify is accessible
        let result = classify("(test)");
        assert!(matches!(result, InputKind::Expression(_)));
    }

    #[test]
    fn test_input_kind_reexport() {
        // Verify InputKind is accessible
        let _kind = InputKind::Empty;
    }

    #[test]
    fn test_chat_kind_reexport() {
        // Verify ChatKind is accessible
        let _chat = ChatKind::Say("test".to_string());
    }

    #[test]
    fn test_repl_error_reexport() {
        // Verify ReplError is accessible
        let err = ReplError::message("test");
        assert!(err.to_string().contains("test"));
    }

    // === New re-export tests for M3 types ===

    #[test]
    fn test_history_entry_reexport() {
        // Verify HistoryEntry is accessible
        let entry = HistoryEntry::new(
            1,
            EntryKind::Eval {
                input: "test".to_string(),
                result: None,
                error: None,
            },
        );
        assert_eq!(entry.index(), 1);
    }

    #[test]
    fn test_entry_kind_reexport() {
        // Verify EntryKind is accessible
        let _kind = EntryKind::Command {
            raw: "help".to_string(),
            output: None,
        };
    }

    #[test]
    fn test_entry_kind_filter_reexport() {
        // Verify EntryKindFilter is accessible
        let _filter = EntryKindFilter::Eval;
    }

    #[test]
    fn test_system_event_reexport() {
        // Verify SystemEvent is accessible
        let _event = SystemEvent::ReplStarted;
    }

    #[test]
    fn test_history_query_reexport() {
        // Verify HistoryQuery is accessible
        let _query = HistoryQuery::new();
    }

    #[test]
    fn test_parse_duration_error_reexport() {
        // Verify ParseDurationError is accessible
        let _err = ParseDurationError::Empty;
    }

    fn test_repl() -> Repl {
        Repl {
            editor: Reedline::create(),
            use_colors: false,
            sessions: SessionManager::with_default_session(),
            config: ReplConfig::default(),
            prompt_session_name: Arc::new(Mutex::new(String::new())),
        }
    }

    #[test]
    fn test_handle_input_eval_replaces_score_only_on_success() {
        let mut repl = test_repl();
        let simple = "(score (part :piano (measure (note c4 :q))))";
        assert!(!repl.handle_input(simple).unwrap());
        assert_eq!(repl.sessions().active().unwrap().summary().part_count, 1);
        for bad in ["(", "(score (part :piano (measure (note z4 :q))))"] {
            assert!(!repl.handle_input(bad).unwrap());
            assert_eq!(repl.sessions().active().unwrap().summary().part_count, 1);
        }
        let session = repl.sessions().active().unwrap();
        assert_eq!(session.history().len(), 3);
        assert!(session.history()[1..].iter().all(|entry| matches!(
            entry.kind(),
            EntryKind::Eval {
                error: Some(_),
                result: None,
                ..
            }
        )));
        assert!(
            !repl
                .handle_input("(score (part :piano) (part :cello))")
                .unwrap()
        );
        let session = repl.sessions().active().unwrap();
        assert_eq!(session.summary().part_count, 2);
        assert_eq!(session.get_result("*").unwrap().parts.len(), 2);
        assert_eq!(session.get_result("**").unwrap().parts.len(), 1);
        for symbol in ["*", "**", "***", "+", "++"] {
            assert!(!repl.handle_input(symbol).unwrap());
        }
    }

    #[test]
    fn test_handle_input_unknown_session_keeps_loop_and_score() {
        let mut repl = test_repl();
        repl.handle_input("(score (part :piano (measure (rest :q))))")
            .unwrap();
        assert!(!repl.handle_input(":session switch missing").unwrap());
        assert_eq!(repl.sessions().active().unwrap().summary().part_count, 1);
        repl.handle_input(":session new Winds").unwrap();
        assert_eq!(repl.sessions().active().unwrap().summary().part_count, 0);
        repl.handle_input(":session switch session-1").unwrap();
        assert_eq!(repl.sessions().active().unwrap().summary().part_count, 1);
        for command in [
            ":set display silent",
            ":settings",
            ":history",
            ":banner",
            "/me waits",
            "",
        ] {
            assert!(!repl.handle_input(command).unwrap());
        }
        assert!(repl.handle_input(":quit").unwrap());
    }

    #[test]
    fn test_handle_input_empty_manager_remains_recoverable() {
        let mut repl = test_repl();
        *repl.sessions_mut() = SessionManager::new();
        for input in [":history", "*", "(score)", "(bad)"] {
            assert!(!repl.handle_input(input).unwrap());
        }
        repl.handle_input(":session new Strings").unwrap();
        assert_eq!(repl.sessions().active().unwrap().name(), "Strings");
    }

    #[test]
    fn test_handle_input_history_and_chat_leave_session_unchanged() {
        for colors in [true, false] {
            let mut repl = test_repl();
            repl.use_colors = colors;
            for input in [" ", "*", "+", "/say hello", "/me tunes"] {
                assert!(!repl.handle_input(input).unwrap());
            }
            assert!(repl.sessions().active().unwrap().history().is_empty());
            let source = "(score (part :piano (measure (rest :q))))";
            assert!(!repl.handle_input(source).unwrap());
            for input in ["*", "+", "**", "++", "***", "+++"] {
                assert!(!repl.handle_input(input).unwrap());
            }
            let session = repl.sessions().active().unwrap();
            assert_eq!(session.history().len(), 1);
            assert_eq!(session.summary().part_count, 1);
        }
    }

    #[test]
    fn test_handle_input_session_prompt_mode_and_exit_history() {
        let mut repl = test_repl();
        for command in [":session new duet", ":set display silent", ":banner"] {
            assert!(!repl.handle_input(command).unwrap());
        }
        assert_eq!(&*repl.prompt_session_name.lock().unwrap(), "duet");
        assert_eq!(
            repl.sessions().active().unwrap().display_mode(),
            DisplayMode::Silent
        );
        let before = repl.sessions().active().unwrap().history().len();
        assert!(before >= 3);
        assert!(repl.handle_input(":quit").unwrap());
        assert_eq!(repl.sessions().active().unwrap().history().len(), before);
    }
}
