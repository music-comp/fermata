//! Display formatting for REPL output.

use owo_colors::OwoColorize;

use crate::ir::score::ScorePartwise;
use crate::lang::error::CompileError;
use crate::musicxml;
use crate::sexpr::{ToSexpr, print_sexpr};

use super::history::{EntryKind, HistoryEntry};
use super::session::{DisplayMode, RenderOptions};

/// Format a successful evaluation result based on display mode.
#[cfg(not(feature = "render"))]
pub fn format_result_for_mode(
    score: &ScorePartwise,
    mode: DisplayMode,
    use_colors: bool,
    _options: &RenderOptions,
) -> Option<String> {
    match mode {
        DisplayMode::Sexpr => Some(format_as_sexpr(score, use_colors)),
        DisplayMode::MusicXml => Some(format_as_musicxml(score, use_colors)),
        DisplayMode::Mei => Some(format_render_placeholder("MEI", use_colors)),
        DisplayMode::Midi => Some(format_render_placeholder("MIDI", use_colors)),
        DisplayMode::Png => Some(format_render_placeholder("PNG", use_colors)),
        DisplayMode::Silent => None,
    }
}

/// Format a successful evaluation result based on display mode (with rendering).
#[cfg(feature = "render")]
pub fn format_result_for_mode(
    score: &ScorePartwise,
    mode: DisplayMode,
    use_colors: bool,
    options: &RenderOptions,
) -> Option<String> {
    use super::render;

    match mode {
        DisplayMode::Sexpr => Some(format_as_sexpr(score, use_colors)),
        DisplayMode::MusicXml => Some(format_as_musicxml(score, use_colors)),
        DisplayMode::Mei => Some(render::format_as_mei(score, use_colors)),
        DisplayMode::Midi => Some(render::format_as_midi(score, use_colors)),
        DisplayMode::Png => render::display_as_png(score, options, use_colors),
        DisplayMode::Silent => None,
    }
}

/// Format a score as S-expression.
pub fn format_as_sexpr(score: &ScorePartwise, use_colors: bool) -> String {
    let sexpr = score.to_sexpr();
    let output = print_sexpr(&sexpr);

    if use_colors {
        format!("{}", output.green())
    } else {
        output
    }
}

/// Format a score as MusicXML.
pub fn format_as_musicxml(score: &ScorePartwise, use_colors: bool) -> String {
    match musicxml::emit(score) {
        Ok(xml) => {
            if use_colors {
                format!("{}", xml.cyan())
            } else {
                xml
            }
        }
        Err(e) => {
            let msg = format!("Failed to emit MusicXML: {}", e);
            if use_colors {
                format!("{}: {}", "Error".red(), msg)
            } else {
                format!("Error: {}", msg)
            }
        }
    }
}

/// Placeholder for verovio-based rendering (requires 'render' feature).
#[cfg(not(feature = "render"))]
fn format_render_placeholder(format: &str, use_colors: bool) -> String {
    let msg = format!(
        "({} rendering requires 'render' feature - use :set display sexpr)",
        format
    );
    if use_colors {
        format!("{}", msg.yellow())
    } else {
        msg
    }
}

/// Format a successful evaluation result (legacy, defaults to sexpr).
pub fn format_eval_result(score: &ScorePartwise, use_colors: bool) -> String {
    format_as_sexpr(score, use_colors)
}

/// Format a compilation error.
pub fn format_compile_error(error: &CompileError, use_colors: bool) -> String {
    let msg = error.to_string();

    if use_colors {
        format!("{}: {}", "Error".red(), msg)
    } else {
        format!("Error: {}", msg)
    }
}

/// Format a general message (info level).
pub fn format_info(message: &str, use_colors: bool) -> String {
    if use_colors {
        format!("{}", message.cyan())
    } else {
        message.to_string()
    }
}

/// Format a warning message.
pub fn format_warning(message: &str, use_colors: bool) -> String {
    if use_colors {
        format!("{}: {}", "Warning".yellow(), message)
    } else {
        format!("Warning: {}", message)
    }
}

/// Format the REPL banner shown at startup.
pub fn format_banner(banner_text: &str, use_colors: bool) -> String {
    let version = crate::VERSION;

    if use_colors {
        format!(
            "{}  {}{}\n  Type {} for help, {} to exit.\n",
            banner_text.bold(),
            "v".yellow(),
            version.bright_yellow().bold(),
            ":help".cyan(),
            ":quit".cyan()
        )
    } else {
        format!(
            "{}\nFermata {} - Interactive music notation\nType :help for help, :quit to exit.\n",
            banner_text, version
        )
    }
}

/// Format a chat message (stub for Phase 6b).
pub fn format_chat_stub(kind: &str, message: &str, use_colors: bool) -> String {
    let output = format!("[Chat {}]: {}", kind, message);

    if use_colors {
        format!("{}", output.dimmed())
    } else {
        output
    }
}

// ---------------------------------------------------------------------------
// History display formatting
// ---------------------------------------------------------------------------

/// Format a single history entry for REPL display.
///
/// Uses `entry.index()` and `entry.kind()` accessor methods (AP-06).
pub fn format_history_entry(entry: &HistoryEntry, use_colors: bool) -> String {
    match entry.kind() {
        EntryKind::Eval {
            input,
            result,
            error,
        } => format_eval_entry(
            entry.index(),
            input,
            result.as_deref(),
            error.as_deref(),
            use_colors,
        ),
        EntryKind::Command { raw, output } => {
            format_command_entry(entry.index(), raw, output.as_deref(), use_colors)
        }
        EntryKind::AiMessage { content, source } => {
            format_message_entry(entry.index(), "ai", source, content, use_colors)
        }
        EntryKind::UserMessage { content } => {
            format_message_entry(entry.index(), "user", "", content, use_colors)
        }
        EntryKind::System { event } => {
            format_system_entry(entry.index(), &format!("{}", event), use_colors)
        }
    }
}

/// Format an Eval history entry.
fn format_eval_entry(
    index: u64,
    input: &str,
    result: Option<&str>,
    error: Option<&str>,
    use_colors: bool,
) -> String {
    let mut lines = Vec::new();

    let in_label = format!("In[{}]:", index);
    if use_colors {
        lines.push(format!("{}  {}", in_label.blue(), input));
    } else {
        lines.push(format!("{}  {}", in_label, input));
    }

    if let Some(err) = error {
        let err_label = format!("Err[{}]:", index);
        if use_colors {
            lines.push(format!("{} {}", err_label.red(), err));
        } else {
            lines.push(format!("{} {}", err_label, err));
        }
    } else if let Some(res) = result {
        let out_label = format!("Out[{}]:", index);
        if use_colors {
            lines.push(format!("{} {}", out_label.green(), res));
        } else {
            lines.push(format!("{} {}", out_label, res));
        }
    }

    lines.join("\n")
}

/// Format a Command history entry.
fn format_command_entry(index: u64, raw: &str, output: Option<&str>, use_colors: bool) -> String {
    let mut lines = Vec::new();

    let in_label = format!("In[{}]:", index);
    if use_colors {
        lines.push(format!("{}  :{}", in_label.blue(), raw));
    } else {
        lines.push(format!("{}  :{}", in_label, raw));
    }

    if let Some(out) = output {
        // Indent multi-line output
        for line in out.lines() {
            lines.push(format!("        {}", line));
        }
    }

    lines.join("\n")
}

/// Format a message (AI or user) history entry.
fn format_message_entry(
    index: u64,
    kind: &str,
    source: &str,
    content: &str,
    use_colors: bool,
) -> String {
    let source_info = if source.is_empty() {
        String::new()
    } else {
        format!(" via {}", source)
    };
    let label = format!("[{}] ({}{})", index, kind, source_info);
    if use_colors {
        format!("{} {}", label.dimmed(), content)
    } else {
        format!("{} {}", label, content)
    }
}

/// Format a system event history entry.
fn format_system_entry(index: u64, description: &str, use_colors: bool) -> String {
    let label = format!("[{}] (system)", index);
    if use_colors {
        format!("{} {}", label.dimmed(), description)
    } else {
        format!("{} {}", label, description)
    }
}

/// Format a list of history entries.
///
/// Returns `"(no matching entries)"` when the list is empty.
pub fn format_history_listing(entries: &[&HistoryEntry], use_colors: bool) -> String {
    if entries.is_empty() {
        return "(no matching entries)".to_string();
    }

    entries
        .iter()
        .map(|e| format_history_entry(e, use_colors))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::part::PartList;

    // Helper to create a minimal ScorePartwise for testing
    fn test_score() -> ScorePartwise {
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

    #[test]
    fn test_format_eval_result_no_colors() {
        let score = test_score();
        let result = format_eval_result(&score, false);
        assert!(result.contains("score"));
    }

    #[test]
    fn test_format_eval_result_with_colors() {
        let score = test_score();
        let result = format_eval_result(&score, true);
        // Should contain the output (color codes vary by terminal)
        assert!(!result.is_empty());
    }

    #[test]
    fn test_format_compile_error_no_colors() {
        let error = CompileError::InvalidPitch("xyz".to_string());
        let result = format_compile_error(&error, false);
        assert!(result.contains("Error:"));
        assert!(result.contains("xyz"));
    }

    #[test]
    fn test_format_compile_error_with_colors() {
        let error = CompileError::InvalidPitch("xyz".to_string());
        let result = format_compile_error(&error, true);
        assert!(result.contains("xyz"));
    }

    #[test]
    fn test_format_info_no_colors() {
        let result = format_info("test message", false);
        assert_eq!(result, "test message");
    }

    #[test]
    fn test_format_info_with_colors() {
        let result = format_info("test message", true);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_format_warning_no_colors() {
        let result = format_warning("something happened", false);
        assert!(result.contains("Warning:"));
        assert!(result.contains("something happened"));
    }

    #[test]
    fn test_format_warning_with_colors() {
        let result = format_warning("something happened", true);
        assert!(result.contains("something happened"));
    }

    #[test]
    fn test_format_banner_no_colors() {
        let result = format_banner("Test Banner", false);
        assert!(result.contains("Test Banner"));
        assert!(result.contains("Fermata"));
        assert!(result.contains(":help"));
        assert!(result.contains(":quit"));
    }

    #[test]
    fn test_format_banner_with_colors() {
        let result = format_banner("Test Banner", true);
        assert!(result.contains("Test Banner"));
        assert!(result.contains(":help"));
    }

    #[test]
    fn test_format_chat_stub_no_colors() {
        let result = format_chat_stub("say", "hello world", false);
        assert!(result.contains("[Chat say]"));
        assert!(result.contains("hello world"));
    }

    #[test]
    fn test_format_chat_stub_with_colors() {
        let result = format_chat_stub("emote", "thinks", true);
        assert!(result.contains("thinks"));
    }

    // === Display mode tests ===

    fn default_options() -> RenderOptions {
        RenderOptions::default()
    }

    #[test]
    fn test_format_result_for_mode_sexpr() {
        let score = test_score();
        let opts = default_options();
        let result = format_result_for_mode(&score, DisplayMode::Sexpr, false, &opts);
        assert!(result.is_some());
        assert!(result.unwrap().contains("score"));
    }

    #[test]
    fn test_format_result_for_mode_musicxml() {
        let score = test_score();
        let opts = default_options();
        let result = format_result_for_mode(&score, DisplayMode::MusicXml, false, &opts);
        assert!(result.is_some());
        let xml = result.unwrap();
        assert!(xml.contains("<?xml"));
        assert!(xml.contains("score-partwise"));
    }

    // MEI/MIDI/PNG tests only check placeholder when render feature is disabled
    #[cfg(not(feature = "render"))]
    #[test]
    fn test_format_result_for_mode_mei() {
        let score = test_score();
        let opts = default_options();
        let result = format_result_for_mode(&score, DisplayMode::Mei, false, &opts);
        assert!(result.is_some());
        assert!(result.unwrap().contains("MEI"));
    }

    #[cfg(not(feature = "render"))]
    #[test]
    fn test_format_result_for_mode_midi() {
        let score = test_score();
        let opts = default_options();
        let result = format_result_for_mode(&score, DisplayMode::Midi, false, &opts);
        assert!(result.is_some());
        assert!(result.unwrap().contains("MIDI"));
    }

    #[cfg(not(feature = "render"))]
    #[test]
    fn test_format_result_for_mode_png() {
        let score = test_score();
        let opts = default_options();
        let result = format_result_for_mode(&score, DisplayMode::Png, false, &opts);
        assert!(result.is_some());
        assert!(result.unwrap().contains("PNG"));
    }

    #[test]
    fn test_format_result_for_mode_silent() {
        let score = test_score();
        let opts = default_options();
        let result = format_result_for_mode(&score, DisplayMode::Silent, false, &opts);
        assert!(result.is_none());
    }

    #[test]
    fn test_format_as_sexpr() {
        let score = test_score();
        let result = format_as_sexpr(&score, false);
        assert!(result.contains("score"));
    }

    #[test]
    fn test_format_as_musicxml() {
        let score = test_score();
        let result = format_as_musicxml(&score, false);
        assert!(result.contains("score-partwise"));
    }

    // === History display tests ===

    use crate::repl::history::{EntryKind, HistoryEntry, SystemEvent};

    // Helper to create a test HistoryEntry (bypasses pub(super) constructor)
    fn test_history_entry(index: u64, kind: EntryKind) -> HistoryEntry {
        // We construct directly in tests since we're in the same crate
        HistoryEntry::new(index, kind)
    }

    #[test]
    fn test_format_history_entry_eval_with_result() {
        let entry = test_history_entry(
            3,
            EntryKind::Eval {
                input: "(score :title \"Test\")".to_string(),
                result: Some("(score ...)".to_string()),
                error: None,
            },
        );
        let output = format_history_entry(&entry, false);
        assert!(output.contains("In[3]:"));
        assert!(output.contains("(score :title \"Test\")"));
        assert!(output.contains("Out[3]:"));
        assert!(output.contains("(score ...)"));
    }

    #[test]
    fn test_format_history_entry_eval_with_error() {
        let entry = test_history_entry(
            7,
            EntryKind::Eval {
                input: "(note xyz :q)".to_string(),
                result: None,
                error: Some("Invalid pitch: xyz".to_string()),
            },
        );
        let output = format_history_entry(&entry, false);
        assert!(output.contains("In[7]:"));
        assert!(output.contains("(note xyz :q)"));
        assert!(output.contains("Err[7]:"));
        assert!(output.contains("Invalid pitch: xyz"));
    }

    #[test]
    fn test_format_history_entry_eval_no_result_no_error() {
        let entry = test_history_entry(
            1,
            EntryKind::Eval {
                input: "(note c4 :q)".to_string(),
                result: None,
                error: None,
            },
        );
        let output = format_history_entry(&entry, false);
        assert!(output.contains("In[1]:"));
        assert!(output.contains("(note c4 :q)"));
        assert!(!output.contains("Out["));
        assert!(!output.contains("Err["));
    }

    #[test]
    fn test_format_history_entry_command_with_output() {
        let entry = test_history_entry(
            5,
            EntryKind::Command {
                raw: "settings".to_string(),
                output: Some("display mode:   sexpr\ndark mode:      auto".to_string()),
            },
        );
        let output = format_history_entry(&entry, false);
        assert!(output.contains("In[5]:"));
        assert!(output.contains(":settings"));
        assert!(output.contains("display mode:   sexpr"));
        assert!(output.contains("dark mode:      auto"));
    }

    #[test]
    fn test_format_history_entry_command_no_output() {
        let entry = test_history_entry(
            2,
            EntryKind::Command {
                raw: "clear".to_string(),
                output: None,
            },
        );
        let output = format_history_entry(&entry, false);
        assert!(output.contains("In[2]:"));
        assert!(output.contains(":clear"));
    }

    #[test]
    fn test_format_history_entry_system() {
        let entry = test_history_entry(
            9,
            EntryKind::System {
                event: SystemEvent::SessionCreated {
                    name: "bach-chorale".to_string(),
                },
            },
        );
        let output = format_history_entry(&entry, false);
        assert!(output.contains("[9] (system)"));
        assert!(output.contains("Session 'bach-chorale' created"));
    }

    #[test]
    fn test_format_history_entry_ai_message() {
        let entry = test_history_entry(
            10,
            EntryKind::AiMessage {
                content: "Try adding a time signature".to_string(),
                source: "mcp".to_string(),
            },
        );
        let output = format_history_entry(&entry, false);
        assert!(output.contains("[10] (ai via mcp)"));
        assert!(output.contains("Try adding a time signature"));
    }

    #[test]
    fn test_format_history_entry_user_message() {
        let entry = test_history_entry(
            11,
            EntryKind::UserMessage {
                content: "What key is this in?".to_string(),
            },
        );
        let output = format_history_entry(&entry, false);
        assert!(output.contains("[11] (user)"));
        assert!(output.contains("What key is this in?"));
    }

    #[test]
    fn test_format_history_entry_with_colors() {
        let entry = test_history_entry(
            1,
            EntryKind::Eval {
                input: "(note c4 :q)".to_string(),
                result: Some("(score ...)".to_string()),
                error: None,
            },
        );
        let output = format_history_entry(&entry, true);
        // Should contain ANSI escape codes
        assert!(output.contains("\x1b["));
        assert!(output.contains("(note c4 :q)"));
    }

    #[test]
    fn test_format_history_listing_empty() {
        let entries: Vec<&HistoryEntry> = vec![];
        let output = format_history_listing(&entries, false);
        assert_eq!(output, "(no matching entries)");
    }

    #[test]
    fn test_format_history_listing_single() {
        let entry = test_history_entry(
            1,
            EntryKind::Eval {
                input: "(note c4 :q)".to_string(),
                result: Some("ok".to_string()),
                error: None,
            },
        );
        let entries: Vec<&HistoryEntry> = vec![&entry];
        let output = format_history_listing(&entries, false);
        assert!(output.contains("In[1]:"));
        assert!(output.contains("Out[1]:"));
    }

    #[test]
    fn test_format_history_listing_multiple() {
        let e1 = test_history_entry(
            1,
            EntryKind::Eval {
                input: "(note c4 :q)".to_string(),
                result: None,
                error: None,
            },
        );
        let e2 = test_history_entry(
            2,
            EntryKind::Command {
                raw: "help".to_string(),
                output: None,
            },
        );
        let entries: Vec<&HistoryEntry> = vec![&e1, &e2];
        let output = format_history_listing(&entries, false);
        assert!(output.contains("In[1]:"));
        assert!(output.contains("In[2]:"));
        // Should be separated by newlines
        assert!(output.lines().count() >= 2);
    }
}
