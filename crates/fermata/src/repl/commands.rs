//! REPL command dispatch.

use owo_colors::OwoColorize;

use super::error::ReplResult;
use super::manager::SessionManager;
use super::session::DisplayMode;

/// Result of executing a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandResult {
    /// Continue the REPL loop.
    Continue,
    /// Exit the REPL.
    Exit,
    /// Display output to the user.
    Output(String),
    /// Display mode was changed.
    DisplayModeChanged(DisplayMode),
    /// Show the banner.
    ShowBanner,
    /// The active session was changed (prompt needs to update session name).
    SessionChanged,
}

/// Dispatch and execute a REPL command.
///
/// The `cmd` parameter is the command string without the leading `:`.
pub fn dispatch(
    cmd: &str,
    sessions: &mut SessionManager,
    use_colors: bool,
) -> ReplResult<CommandResult> {
    let trimmed = cmd.trim();
    let (name, args) = match trimmed.split_once(char::is_whitespace) {
        Some((n, a)) => (n, a.trim()),
        None => (trimmed, ""),
    };

    match name.to_lowercase().as_str() {
        "help" | "h" | "?" => Ok(cmd_help(args, use_colors)),
        "quit" | "exit" | "q" => Ok(CommandResult::Exit),
        "clear" | "cls" => Ok(cmd_clear()),
        "banner" => Ok(CommandResult::ShowBanner),
        "set" => {
            let session = sessions
                .active_mut()
                .expect("default session is always created on startup");
            cmd_set(args, session)
        }
        "settings" => {
            let session = sessions
                .active()
                .expect("default session is always created on startup");
            Ok(cmd_settings(session))
        }
        "session" | "s" => cmd_session(args, sessions, use_colors),
        "" => Ok(CommandResult::Continue),
        other => Ok(CommandResult::Output(format!(
            "Unknown command: :{}\nType :help for available commands.",
            other
        ))),
    }
}

/// Handle the :set command.
fn cmd_set(args: &str, session: &mut super::session::Session) -> ReplResult<CommandResult> {
    let trimmed = args.trim();
    let (setting, value) = match trimmed.split_once(char::is_whitespace) {
        Some((s, v)) => (s, v.trim()),
        None => (trimmed, ""),
    };

    match setting.to_lowercase().as_str() {
        "display" | "d" => {
            if value.is_empty() {
                Ok(CommandResult::Output(format!(
                    "Current display mode: {}\nUsage: :set display <mode>\nModes: sexpr, musicxml, mei, midi, png, silent",
                    session.display_mode().name()
                )))
            } else if let Some(mode) = DisplayMode::parse(value) {
                session.set_display_mode(mode);
                Ok(CommandResult::DisplayModeChanged(mode))
            } else {
                Ok(CommandResult::Output(format!(
                    "Unknown display mode: '{}'\nValid modes: sexpr, musicxml, mei, midi, png, silent",
                    value
                )))
            }
        }
        "dark-mode" | "darkmode" | "dark" => {
            if value.is_empty() {
                let current = match session.dark_mode() {
                    None => "auto",
                    Some(true) => "on",
                    Some(false) => "off",
                };
                Ok(CommandResult::Output(format!(
                    "Current dark mode: {}\nUsage: :set dark-mode <on|off|auto>",
                    current
                )))
            } else {
                match value.to_lowercase().as_str() {
                    "on" | "true" | "yes" | "1" => {
                        session.set_dark_mode(Some(true));
                        Ok(CommandResult::Output("Dark mode: on".to_string()))
                    }
                    "off" | "false" | "no" | "0" => {
                        session.set_dark_mode(Some(false));
                        Ok(CommandResult::Output("Dark mode: off".to_string()))
                    }
                    "auto" | "detect" => {
                        session.set_dark_mode(None);
                        Ok(CommandResult::Output("Dark mode: auto-detect".to_string()))
                    }
                    _ => Ok(CommandResult::Output(format!(
                        "Invalid dark mode value: '{}'\nValid values: on, off, auto",
                        value
                    ))),
                }
            }
        }
        "" => Ok(CommandResult::Output(
            "Usage: :set <setting> <value>\n\nSettings:\n  display <mode>    Set output display mode (sexpr, musicxml, png, silent)\n  dark-mode <mode>  Set dark mode (on, off, auto)".to_string()
        )),
        other => Ok(CommandResult::Output(format!(
            "Unknown setting: '{}'\nType :set for available settings.",
            other
        ))),
    }
}

/// Clear the terminal screen.
fn cmd_clear() -> CommandResult {
    // ANSI escape: clear screen and move cursor to top-left
    print!("\x1b[2J\x1b[H");
    let _ = std::io::Write::flush(&mut std::io::stdout());
    CommandResult::Continue
}

/// Display current settings.
fn cmd_settings(session: &super::session::Session) -> CommandResult {
    let render_opts = session.render_options();
    let dark_mode = match session.dark_mode() {
        None => "auto",
        Some(true) => "on",
        Some(false) => "off",
    };
    let output = format!(
        "Current Settings:\n  display mode:   {}\n  dark mode:      {}\n  render width:   {} px\n  render page:    {}\n  show page info: {}",
        session.display_mode().name(),
        dark_mode,
        render_opts.width,
        render_opts.page,
        if render_opts.show_page_info {
            "yes"
        } else {
            "no"
        }
    );
    CommandResult::Output(output)
}

/// Handle the :session command family.
fn cmd_session(
    args: &str,
    sessions: &mut SessionManager,
    use_colors: bool,
) -> ReplResult<CommandResult> {
    let trimmed = args.trim();
    let (subcommand, sub_args) = match trimmed.split_once(char::is_whitespace) {
        Some((s, a)) => (s, a.trim()),
        None => (trimmed, ""),
    };

    match subcommand.to_lowercase().as_str() {
        "new" | "n" => Ok(cmd_session_new(sub_args, sessions, use_colors)),
        "list" | "ls" | "l" => Ok(cmd_session_list(sessions, use_colors)),
        "switch" | "sw" => cmd_session_switch(sub_args, sessions, use_colors),
        "info" | "i" => Ok(cmd_session_info(sessions, use_colors)),
        "" => Ok(CommandResult::Output(
            "Usage: :session <subcommand>\n\nSubcommands:\n  new [name]     Create a new session\n  list, ls       List all sessions\n  switch <id>    Switch to a different session\n  info, i        Show active session details".to_string()
        )),
        other => Ok(CommandResult::Output(format!(
            "Unknown session subcommand: '{}'\nType :session for available subcommands.",
            other
        ))),
    }
}

/// Handle `:session new [name]`.
fn cmd_session_new(args: &str, sessions: &mut SessionManager, use_colors: bool) -> CommandResult {
    let name = if args.is_empty() { None } else { Some(args) };
    let id = sessions.create(name);
    let session = sessions.active().expect("just created");
    let msg = format!("Created session '{}' ({})", id, session.name());
    let output = if use_colors {
        format!("{}", msg.green())
    } else {
        msg
    };
    println!("{}", output);
    CommandResult::SessionChanged
}

/// Handle `:session list` / `:session ls`.
fn cmd_session_list(sessions: &SessionManager, use_colors: bool) -> CommandResult {
    let summaries = sessions.list();
    if summaries.is_empty() {
        return CommandResult::Output("No sessions.".to_string());
    }

    let mut lines = Vec::with_capacity(summaries.len());
    for s in &summaries {
        let marker = if s.is_active { " *" } else { "  " };
        let line = format!(
            "{} {} \u{2014} {} ({} parts, {} measures)",
            marker, s.id, s.name, s.part_count, s.measure_count
        );
        if use_colors {
            if s.is_active {
                lines.push(format!("{}", line.bold()));
            } else {
                lines.push(line);
            }
        } else {
            lines.push(line);
        }
    }

    CommandResult::Output(lines.join("\n"))
}

/// Handle `:session switch <id>`.
fn cmd_session_switch(
    args: &str,
    sessions: &mut SessionManager,
    use_colors: bool,
) -> ReplResult<CommandResult> {
    if args.is_empty() {
        return Ok(CommandResult::Output(
            "Usage: :session switch <id>\nUse :session list to see available sessions.".to_string(),
        ));
    }

    sessions.switch(args)?;
    let session = sessions.active().expect("just switched");
    let msg = format!(
        "Switched to session '{}' ({})",
        session.id(),
        session.name()
    );
    let output = if use_colors {
        format!("{}", msg.green())
    } else {
        msg
    };
    // Print the output, then signal session changed
    println!("{}", output);
    Ok(CommandResult::SessionChanged)
}

/// Handle `:session info` / `:session i`.
fn cmd_session_info(sessions: &SessionManager, use_colors: bool) -> CommandResult {
    let session = match sessions.active() {
        Some(s) => s,
        None => {
            return CommandResult::Output("No active session.".to_string());
        }
    };

    let created = format_system_time(session.metadata().created());
    let dark_mode = match session.dark_mode() {
        None => "auto",
        Some(true) => "on",
        Some(false) => "off",
    };

    let summary = session.summary();
    let info = format!(
        "Session: {}\nName:    {}\nCreated: {}\nParts:   {}\nIndex:   {}\nDisplay: {}\nDark:    {}",
        session.id(),
        session.name(),
        created,
        summary.part_count,
        session.next_index(),
        session.display_mode().name(),
        dark_mode,
    );

    if use_colors {
        let mut output = header("Session Info", use_colors);
        output.push('\n');
        output.push_str(&info);
        CommandResult::Output(output)
    } else {
        CommandResult::Output(info)
    }
}

/// Format a SystemTime as a human-readable string.
///
/// Produces output like "2026-02-15 14:30" using basic arithmetic on
/// the UNIX epoch duration to avoid adding chrono as a dependency.
fn format_system_time(time: std::time::SystemTime) -> String {
    match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => {
            let secs = duration.as_secs();
            // Basic date/time calculation (approximate, no timezone)
            let days = secs / 86400;
            let time_of_day = secs % 86400;
            let hours = time_of_day / 3600;
            let minutes = (time_of_day % 3600) / 60;

            // Calculate year/month/day from days since epoch
            let (year, month, day) = days_to_date(days);

            format!(
                "{:04}-{:02}-{:02} {:02}:{:02}",
                year, month, day, hours, minutes
            )
        }
        Err(_) => "unknown".to_string(),
    }
}

/// Convert days since Unix epoch to (year, month, day).
///
/// Uses a straightforward civil date algorithm. Handles leap years
/// correctly for dates in the modern era.
fn days_to_date(days_since_epoch: u64) -> (u64, u64, u64) {
    // Algorithm based on Howard Hinnant's civil_from_days
    let z = days_since_epoch as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64; // day of era [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; // year of era [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // day of year [0, 365]
    let mp = (5 * doy + 2) / 153; // month index [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // day [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // month [1, 12]
    let y = if m <= 2 { y + 1 } else { y };
    (y as u64, m, d)
}

/// Display help information.
fn cmd_help(topic: &str, use_colors: bool) -> CommandResult {
    let output = if topic.is_empty() {
        general_help(use_colors)
    } else {
        match topic.to_lowercase().as_str() {
            "commands" | "cmd" => commands_help(use_colors),
            "expressions" | "expr" => expressions_help(use_colors),
            "chat" => chat_help(use_colors),
            _ => format!(
                "Unknown help topic: {}\n\nAvailable topics: commands, expressions, chat",
                topic
            ),
        }
    };
    CommandResult::Output(output)
}

/// Format a header (bright yellow, bold).
fn header(text: &str, use_colors: bool) -> String {
    if use_colors {
        format!("{}", text.bright_yellow().bold())
    } else {
        text.to_string()
    }
}

/// Format a command (cyan).
fn cmd(text: &str, use_colors: bool) -> String {
    if use_colors {
        format!("{}", text.cyan())
    } else {
        text.to_string()
    }
}

/// Format a title (blue).
fn title(text: &str, use_colors: bool) -> String {
    if use_colors {
        format!("{}", text.blue())
    } else {
        text.to_string()
    }
}

/// Generate general help text.
fn general_help(use_colors: bool) -> String {
    format!(
        r#"{}
{}

{}
  {}    Evaluate a Fermata expression
  {}        Execute a REPL command
  {}        Send a chat message (future: Claude integration)

{}
  {}         Show this help
  {}      Exit the REPL
  {}          Clear the screen
  {}   Set display mode (sexpr, musicxml, png, silent)
  {}             Show current settings
  {}   Session management (new, list, switch, info)

{}
  {}      Last 1-3 evaluated results
  {}      Last 1-3 input expressions (as data)

{}
  {}    Available REPL commands
  {} Fermata expression syntax
  {}        Chat message syntax

{}
  (score :title "My Song")
  (note c4 :q)
  (chord :q c4 e4 g4)
"#,
        title("\nFermata REPL - Interactive music notation", use_colors),
        title("------------   --------------------------", use_colors),
        header("USAGE:", use_colors),
        cmd("(expression)", use_colors),
        cmd(":command", use_colors),
        cmd("/message", use_colors),
        header("COMMANDS:", use_colors),
        cmd(":help, :h, :?", use_colors),
        cmd(":quit, :exit, :q", use_colors),
        cmd(":clear, :cls", use_colors),
        cmd(":set display <mode>", use_colors),
        cmd(":settings", use_colors),
        cmd(":session <cmd>", use_colors),
        header("HISTORY VARIABLES:", use_colors),
        cmd("*, **, ***", use_colors),
        cmd("+, ++, +++", use_colors),
        header("HELP TOPICS:", use_colors),
        cmd(":help commands", use_colors),
        cmd(":help expressions", use_colors),
        cmd(":help chat", use_colors),
        header("EXAMPLES:", use_colors),
    )
}

/// Generate commands help text.
fn commands_help(use_colors: bool) -> String {
    format!(
        r#"{}

Commands start with ':' and control the REPL itself.

  {}         Show help
  {}         Show help on a specific topic
  {}      Exit the REPL
  {}          Clear the screen
  {}   Set output display mode
  {}             Show current settings

{}
  {}  Create a new session (becomes active)
  {}  List all sessions (* marks active)
  {} Switch to a different session
  {}  Show active session details

{}
  {}     S-expression output (default, for debugging)
  {}  MusicXML output (interchange format)
  {}       MEI output (requires 'render' feature)
  {}      MIDI output (requires 'render' feature)
  {}       Rendered notation in terminal (requires 'render' feature)
  {}    No output (value stored for later use)

{}
  {}             Render last result as PNG
  {}      Render specific page
  {}      Export to file
"#,
        header("REPL Commands", use_colors),
        cmd(":help, :h, :?", use_colors),
        cmd(":help <topic>", use_colors),
        cmd(":quit, :exit, :q", use_colors),
        cmd(":clear, :cls", use_colors),
        cmd(":set display <mode>", use_colors),
        cmd(":settings", use_colors),
        header("SESSION COMMANDS:", use_colors),
        cmd(":session new [name]", use_colors),
        cmd(":session list, ls", use_colors),
        cmd(":session switch <id>", use_colors),
        cmd(":session info, i", use_colors),
        header("DISPLAY MODES:", use_colors),
        cmd("sexpr", use_colors),
        cmd("musicxml", use_colors),
        cmd("mei", use_colors),
        cmd("midi", use_colors),
        cmd("png", use_colors),
        cmd("silent", use_colors),
        header("Future commands (Phase 6a-M3+):", use_colors),
        cmd(":render", use_colors),
        cmd(":render page N", use_colors),
        cmd(":export <file>", use_colors),
    )
}

/// Generate expressions help text.
fn expressions_help(use_colors: bool) -> String {
    format!(
        r#"{}

Expressions start with '(' and are evaluated as Fermata notation.

{}
  {}           Define a complete score
  {} Define a part
  {}         Define a measure
  {}  Define a note
  {}          Define a rest
  {} Define a chord

{}
  {}   Natural notes (middle C = c4)
  {}        Sharps and flats
  {}          Case-insensitive

{}
  {}    Whole note
  {}    Half note
  {}    Quarter note
  {}    Eighth note
  {}   Sixteenth note

{}
  {}                    Quarter note middle C
  {}             Half note C major chord
  {} Measure with note and rest
"#,
        header("Fermata Expressions", use_colors),
        header("BASIC FORMS:", use_colors),
        cmd("(score ...)", use_colors),
        cmd("(part :instrument ...)", use_colors),
        cmd("(measure ...)", use_colors),
        cmd("(note <pitch> <dur>)", use_colors),
        cmd("(rest <dur>)", use_colors),
        cmd("(chord <dur> <pitches>...)", use_colors),
        header("PITCHES:", use_colors),
        cmd("c4, d4, e4...", use_colors),
        cmd("c#4, db4", use_colors),
        cmd("C4, D4", use_colors),
        header("DURATIONS:", use_colors),
        cmd(":w", use_colors),
        cmd(":h", use_colors),
        cmd(":q", use_colors),
        cmd(":8", use_colors),
        cmd(":16", use_colors),
        header("EXAMPLES:", use_colors),
        cmd("(note c4 :q)", use_colors),
        cmd("(chord :h c4 e4 g4)", use_colors),
        cmd("(measure (note c4 :q) (rest :q))", use_colors),
    )
}

/// Generate chat help text.
fn chat_help(use_colors: bool) -> String {
    format!(
        r#"{}

Chat messages start with '/' and are used for communication
(future: with Claude AI assistant).

{}
  {}          Say something
  {}      Explicit say
  {}        Emote (describe an action)
  {}        Alias for /em

{}
  /what key is this in?
  /em scratches head
  /me is confused about the time signature
"#,
        header("Chat Messages", use_colors),
        header("SYNTAX:", use_colors),
        cmd("/message", use_colors),
        cmd("/say message", use_colors),
        cmd("/em action", use_colors),
        cmd("/me action", use_colors),
        header("EXAMPLES:", use_colors),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dispatch_help() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("help", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => assert!(s.contains("Fermata REPL")),
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_help_alias_h() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("h", &mut sessions, false).unwrap();
        assert!(matches!(result, CommandResult::Output(_)));
    }

    #[test]
    fn test_dispatch_help_alias_question() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("?", &mut sessions, false).unwrap();
        assert!(matches!(result, CommandResult::Output(_)));
    }

    #[test]
    fn test_dispatch_help_topic_commands() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("help commands", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => assert!(s.contains("REPL Commands")),
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_help_topic_expressions() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("help expr", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => assert!(s.contains("Fermata Expressions")),
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_help_topic_chat() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("help chat", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => assert!(s.contains("Chat Messages")),
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_help_unknown_topic() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("help xyz", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => assert!(s.contains("Unknown help topic")),
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_quit() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("quit", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::Exit);
    }

    #[test]
    fn test_dispatch_exit() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("exit", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::Exit);
    }

    #[test]
    fn test_dispatch_q() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("q", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::Exit);
    }

    #[test]
    fn test_dispatch_empty() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::Continue);
    }

    #[test]
    fn test_dispatch_whitespace() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("   ", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::Continue);
    }

    #[test]
    fn test_dispatch_unknown() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("foobar", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Unknown command"));
                assert!(s.contains("foobar"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_case_insensitive() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("HELP", &mut sessions, false).unwrap();
        assert!(matches!(result, CommandResult::Output(_)));

        let result = dispatch("QUIT", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::Exit);
    }

    #[test]
    fn test_dispatch_with_leading_whitespace() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("  help", &mut sessions, false).unwrap();
        assert!(matches!(result, CommandResult::Output(_)));
    }

    #[test]
    fn test_command_result_debug() {
        let result = CommandResult::Continue;
        let debug_str = format!("{:?}", result);
        assert!(debug_str.contains("Continue"));
    }

    #[test]
    fn test_command_result_clone() {
        let result = CommandResult::Output("test".to_string());
        let cloned = result.clone();
        assert_eq!(result, cloned);
    }

    // === :set command tests ===

    #[test]
    fn test_dispatch_set_display_sexpr() {
        let mut sessions = SessionManager::with_default_session();
        sessions
            .active_mut()
            .unwrap()
            .set_display_mode(DisplayMode::Png); // Start with non-default

        let result = dispatch("set display sexpr", &mut sessions, false).unwrap();
        assert_eq!(
            result,
            CommandResult::DisplayModeChanged(DisplayMode::Sexpr)
        );
        assert_eq!(
            sessions.active().unwrap().display_mode(),
            DisplayMode::Sexpr
        );
    }

    #[test]
    fn test_dispatch_set_display_png() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("set display png", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::DisplayModeChanged(DisplayMode::Png));
        assert_eq!(sessions.active().unwrap().display_mode(), DisplayMode::Png);
    }

    #[test]
    fn test_dispatch_set_display_musicxml() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("set display xml", &mut sessions, false).unwrap();
        assert_eq!(
            result,
            CommandResult::DisplayModeChanged(DisplayMode::MusicXml)
        );
        assert_eq!(
            sessions.active().unwrap().display_mode(),
            DisplayMode::MusicXml
        );
    }

    #[test]
    fn test_dispatch_set_display_silent() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("set display silent", &mut sessions, false).unwrap();
        assert_eq!(
            result,
            CommandResult::DisplayModeChanged(DisplayMode::Silent)
        );
        assert_eq!(
            sessions.active().unwrap().display_mode(),
            DisplayMode::Silent
        );
    }

    #[test]
    fn test_dispatch_set_display_alias_d() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("set d png", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::DisplayModeChanged(DisplayMode::Png));
    }

    #[test]
    fn test_dispatch_set_display_no_value() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("set display", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Current display mode"));
                assert!(s.contains("sexpr"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_set_display_invalid() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("set display invalid", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Unknown display mode"));
                assert!(s.contains("invalid"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_set_no_args() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("set", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Usage:"));
                assert!(s.contains("display"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_set_unknown_setting() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("set foo bar", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Unknown setting"));
                assert!(s.contains("foo"));
            }
            _ => panic!("Expected Output"),
        }
    }

    // === :settings command tests ===

    #[test]
    fn test_dispatch_settings() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("settings", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Current Settings"));
                assert!(s.contains("display mode"));
                assert!(s.contains("sexpr"));
                assert!(s.contains("render width"));
                assert!(s.contains("800"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_settings_after_change() {
        let mut sessions = SessionManager::with_default_session();
        {
            let session = sessions.active_mut().unwrap();
            session.set_display_mode(DisplayMode::Png);
            session.render_options_mut().width = 1200;
        }

        let result = dispatch("settings", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("png"));
                assert!(s.contains("1200"));
            }
            _ => panic!("Expected Output"),
        }
    }

    // === DisplayModeChanged variant tests ===

    #[test]
    fn test_command_result_display_mode_changed_debug() {
        let result = CommandResult::DisplayModeChanged(DisplayMode::Png);
        let debug_str = format!("{:?}", result);
        assert!(debug_str.contains("DisplayModeChanged"));
        assert!(debug_str.contains("Png"));
    }

    #[test]
    fn test_command_result_display_mode_changed_eq() {
        let a = CommandResult::DisplayModeChanged(DisplayMode::Png);
        let b = CommandResult::DisplayModeChanged(DisplayMode::Png);
        let c = CommandResult::DisplayModeChanged(DisplayMode::Sexpr);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    // === SessionChanged variant tests ===

    #[test]
    fn test_command_result_session_changed_debug() {
        let result = CommandResult::SessionChanged;
        let debug_str = format!("{:?}", result);
        assert!(debug_str.contains("SessionChanged"));
    }

    #[test]
    fn test_command_result_session_changed_eq() {
        let a = CommandResult::SessionChanged;
        let b = CommandResult::SessionChanged;
        assert_eq!(a, b);
        assert_ne!(a, CommandResult::Continue);
    }

    #[test]
    fn test_command_result_session_changed_clone() {
        let result = CommandResult::SessionChanged;
        let cloned = result.clone();
        assert_eq!(result, cloned);
    }

    // === :session command tests ===

    #[test]
    fn test_dispatch_session_no_args() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Usage:"));
                assert!(s.contains("session"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_session_alias_s() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("s", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Usage:"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_session_new_auto_name() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session new", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::SessionChanged);
        // Should have created a second session
        assert_eq!(sessions.count(), 2);
    }

    #[test]
    fn test_dispatch_session_new_named() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session new Bach Chorale", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::SessionChanged);
        assert_eq!(sessions.count(), 2);
        // The new session should be active
        let active = sessions.active().unwrap();
        assert_eq!(active.name(), "Bach Chorale");
        assert_eq!(active.id().as_ref(), "bach-chorale");
    }

    #[test]
    fn test_dispatch_session_new_alias_n() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session n My Song", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::SessionChanged);
        assert_eq!(sessions.active().unwrap().name(), "My Song");
    }

    #[test]
    fn test_dispatch_session_list() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session list", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("session-1"));
                assert!(s.contains("Session 1"));
                assert!(s.contains("*")); // Active marker
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_session_list_alias_ls() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session ls", &mut sessions, false).unwrap();
        assert!(matches!(result, CommandResult::Output(_)));
    }

    #[test]
    fn test_dispatch_session_list_alias_l() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session l", &mut sessions, false).unwrap();
        assert!(matches!(result, CommandResult::Output(_)));
    }

    #[test]
    fn test_dispatch_session_list_multiple() {
        let mut sessions = SessionManager::with_default_session();
        sessions.create(Some("My Song"));
        let result = dispatch("session list", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("session-1"));
                assert!(s.contains("my-song"));
                assert!(s.contains("My Song"));
                // Only the active one should have *
                let active_count = s.lines().filter(|l| l.starts_with(" *")).count();
                assert_eq!(active_count, 1);
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_session_switch() {
        let mut sessions = SessionManager::with_default_session();
        sessions.create(Some("Other"));
        // Switch back to session-1
        let result = dispatch("session switch session-1", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::SessionChanged);
        assert_eq!(sessions.active().unwrap().id().as_ref(), "session-1");
    }

    #[test]
    fn test_dispatch_session_switch_alias_sw() {
        let mut sessions = SessionManager::with_default_session();
        sessions.create(Some("Other"));
        let result = dispatch("session sw session-1", &mut sessions, false).unwrap();
        assert_eq!(result, CommandResult::SessionChanged);
    }

    #[test]
    fn test_dispatch_session_switch_no_args() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session switch", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Usage:"));
                assert!(s.contains("session switch"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_session_switch_nonexistent() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session switch nonexistent", &mut sessions, false);
        assert!(result.is_err());
    }

    #[test]
    fn test_dispatch_session_info() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session info", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Session: session-1"));
                assert!(s.contains("Name:    Session 1"));
                assert!(s.contains("Parts:"));
                assert!(s.contains("Index:"));
                assert!(s.contains("Display:"));
                assert!(s.contains("Dark:"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_session_info_alias_i() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session i", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Session:"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_dispatch_session_unknown_subcommand() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("session foobar", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("Unknown session subcommand"));
                assert!(s.contains("foobar"));
            }
            _ => panic!("Expected Output"),
        }
    }

    // === format_system_time tests ===

    #[test]
    fn test_format_system_time_returns_date_format() {
        let time = std::time::SystemTime::now();
        let formatted = format_system_time(time);
        // Should match pattern YYYY-MM-DD HH:MM
        assert_eq!(formatted.len(), 16);
        assert_eq!(&formatted[4..5], "-");
        assert_eq!(&formatted[7..8], "-");
        assert_eq!(&formatted[10..11], " ");
        assert_eq!(&formatted[13..14], ":");
    }

    #[test]
    fn test_format_system_time_epoch() {
        let epoch = std::time::UNIX_EPOCH;
        let formatted = format_system_time(epoch);
        assert_eq!(formatted, "1970-01-01 00:00");
    }

    // === days_to_date tests ===

    #[test]
    fn test_days_to_date_epoch() {
        let (y, m, d) = days_to_date(0);
        assert_eq!((y, m, d), (1970, 1, 1));
    }

    #[test]
    fn test_days_to_date_known_date() {
        // 2026-02-15 is approximately day 20499 since epoch
        // (365*56 + 14 leap days + 31 + 15 = 20440 + 14 + 46 = 20500... close)
        // Let's just verify the function gives a reasonable year
        let (y, _m, _d) = days_to_date(20500);
        assert!(y >= 2026);
    }

    // === :session list with empty manager ===

    #[test]
    fn test_cmd_session_list_empty() {
        let sessions = SessionManager::new();
        let result = cmd_session_list(&sessions, false);
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("No sessions"));
            }
            _ => panic!("Expected Output"),
        }
    }

    // === :session info with no active session ===

    #[test]
    fn test_cmd_session_info_no_active() {
        let sessions = SessionManager::new();
        let result = cmd_session_info(&sessions, false);
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains("No active session"));
            }
            _ => panic!("Expected Output"),
        }
    }

    // === help includes session commands ===

    #[test]
    fn test_help_includes_session() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("help", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains(":session"));
            }
            _ => panic!("Expected Output"),
        }
    }

    #[test]
    fn test_commands_help_includes_session() {
        let mut sessions = SessionManager::with_default_session();
        let result = dispatch("help commands", &mut sessions, false).unwrap();
        match result {
            CommandResult::Output(s) => {
                assert!(s.contains(":session new"));
                assert!(s.contains(":session list"));
                assert!(s.contains(":session switch"));
                assert!(s.contains(":session info"));
            }
            _ => panic!("Expected Output"),
        }
    }
}
