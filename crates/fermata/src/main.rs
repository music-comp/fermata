//! Fermata CLI - Compiler for Fermata S-expression music notation.
//!
//! # Usage
//!
//! ```bash
//! # Check if a file is valid
//! fermata check score.fm
//!
//! # Compile to MusicXML
//! fermata compile score.fm -o score.musicxml
//!
//! # Show reference information
//! fermata show durations
//! fermata show targets --format json
//!
//! # Show version
//! fermata --version
//!
//! # Show help
//! fermata --help
//! ```

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use owo_colors::OwoColorize;

use fermata::KeyPolicy;
use fermata::lang::{check, compile_with_key_policy};
use fermata::musicxml::{emit, parse};
use fermata::repl::Repl;
use fermata::sexpr::{ToSexpr, print_sexpr};

mod import;
mod show;

#[derive(Clone, Copy, ValueEnum)]
enum ImportFormat {
    /// Editable Fermata notation for scores that round-trip without loss.
    Fermata,
    /// Structural IR dump for inspection, outside the compiler grammar.
    Structural,
}

/// An S-expression DSL for music notation
#[derive(Parser)]
#[command(name = "fermata", version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    /// Disable colored output
    #[arg(long, global = true)]
    no_color: bool,

    /// Set log level (error, warn, info, debug, trace). Use 'debug' for verbose output; 'trace' includes noisy dependency logs.
    #[arg(short = 'l', long, global = true, default_value = "warn")]
    log_level: String,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a Fermata file to MusicXML
    Compile {
        /// Input file (use '-' for stdin)
        #[arg(value_name = "FILE")]
        file: Option<String>,

        /// Output file (omit for stdout)
        #[arg(short, long, value_name = "FILE")]
        output: Option<String>,

        /// Output format
        #[arg(short, long, value_enum, default_value_t = OutputTarget::MusicXml)]
        target: OutputTarget,

        /// Opening key behavior (defaults to default-to-c-major)
        #[arg(long, value_enum)]
        key_policy: Option<CliKeyPolicy>,
    },

    /// Check if a Fermata file is valid
    Check {
        /// Input file (use '-' for stdin)
        #[arg(value_name = "FILE")]
        file: Option<String>,
    },

    /// Import MusicXML and convert to Fermata Lisp
    Import {
        /// Output representation
        #[arg(long, value_enum, default_value = "fermata")]
        format: ImportFormat,
        /// Opening key behavior for editable import (defaults to default-to-c-major)
        #[arg(long, value_enum)]
        key_policy: Option<CliKeyPolicy>,
        /// Input MusicXML file (use '-' for stdin)
        #[arg(value_name = "FILE")]
        file: Option<String>,

        /// Output file (omit for stdout)
        #[arg(short, long, value_name = "FILE")]
        output: Option<String>,
    },

    /// Display reference information
    Show {
        /// Topic to display
        #[command(subcommand)]
        topic: ShowTopic,

        /// Output format
        #[arg(long, value_enum, default_value_t = OutputFormat::Text, global = true)]
        format: OutputFormat,
    },

    /// Start the interactive REPL
    Repl,
}

/// Opening key behavior for compilation and editable import.
#[derive(Clone, Copy, ValueEnum)]
enum CliKeyPolicy {
    /// Preserve explicit keys and supply C major for an omitted opening key.
    DefaultToCMajor,
    /// Emit only explicitly declared keys.
    ExplicitOnly,
}

impl From<CliKeyPolicy> for KeyPolicy {
    fn from(policy: CliKeyPolicy) -> Self {
        match policy {
            CliKeyPolicy::DefaultToCMajor => Self::DefaultToCMajor,
            CliKeyPolicy::ExplicitOnly => Self::ExplicitOnly,
        }
    }
}

/// Output target format for compilation
#[derive(Clone, ValueEnum)]
enum OutputTarget {
    /// MusicXML format
    #[value(alias = "xml")]
    MusicXml,
    /// LilyPond format (not yet implemented)
    #[value(alias = "ly")]
    LilyPond,
}

/// Output format for show commands
#[derive(Clone, Copy, ValueEnum, Default)]
pub enum OutputFormat {
    /// Human-readable text with colors
    #[default]
    Text,
    /// Machine-readable JSON
    Json,
}

/// Topics for the show command
#[derive(Clone, Subcommand)]
pub enum ShowTopic {
    /// Supported output formats
    Targets,
    /// Quick syntax reference
    Syntax,
    /// Duration symbols (:w, :h, :q, :8, etc.)
    Durations,
    /// Pitch notation (C4, D#5, Bb3, etc.)
    Pitches,
    /// Available clefs
    Clefs,
    /// Key signatures and modes
    Keys,
    /// Dynamic markings (pp, p, mp, mf, f, ff, etc.)
    Dynamics,
    /// Articulation types
    Articulations,
    /// Ornament types
    Ornaments,
    /// Instrument shortcuts
    Instruments,
    /// Barline types
    Barlines,
    /// Accidental variations
    Accidentals,
    /// Notehead shapes
    Noteheads,
    /// Fermata shapes
    Fermatas,
}

/// Entry point
fn main() -> ExitCode {
    let cli = Cli::parse();

    // Determine if colors should be used
    let use_colors = !cli.no_color && std::env::var("NO_COLOR").is_err();

    // Initialize logging (stderr to avoid interleaving with REPL output)
    let log_level: twyg::LogLevel = cli.log_level.parse().unwrap_or(twyg::LogLevel::Warn);
    if let Ok(log_opts) = twyg::OptsBuilder::new()
        .coloured(use_colors)
        .output(twyg::Output::Stderr)
        .level(log_level)
        .report_caller(false)
        .build()
    {
        // Ignore InitError (logger already set, e.g. in tests)
        match twyg::setup(log_opts) {
            Ok(_) | Err(twyg::TwygError::InitError) => {}
            Err(e) => eprintln!("Warning: Failed to initialize logger: {:?}", e),
        }
    }

    match cli.command {
        Some(Commands::Compile {
            file,
            output,
            target,
            key_policy,
        }) => cmd_compile(
            file.as_deref(),
            output.as_deref(),
            target,
            key_policy,
            use_colors,
        ),
        Some(Commands::Check { file }) => cmd_check(file.as_deref(), use_colors),
        Some(Commands::Import {
            file,
            output,
            format,
            key_policy,
        }) => cmd_import(
            file.as_deref(),
            output.as_deref(),
            format,
            key_policy,
            use_colors,
        ),
        Some(Commands::Show { topic, format }) => show::run(topic, format, use_colors),
        Some(Commands::Repl) | None => {
            // Launch the interactive REPL (default when no command given)
            cmd_repl(use_colors)
        }
    }
}

/// REPL command - start interactive session
fn cmd_repl(use_colors: bool) -> ExitCode {
    match Repl::new(use_colors) {
        Ok(mut repl) => match repl.run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("REPL error: {}", e);
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("Failed to start REPL: {}", e);
            ExitCode::FAILURE
        }
    }
}

/// Print an error message with optional coloring.
fn print_error(label: &str, message: &str, use_colors: bool) {
    if use_colors {
        eprintln!("{}: {}", label.red(), message);
    } else {
        eprintln!("{}: {}", label, message);
    }
}

/// Compile command
fn cmd_compile(
    file: Option<&str>,
    output: Option<&str>,
    target: OutputTarget,
    key_policy: Option<CliKeyPolicy>,
    use_colors: bool,
) -> ExitCode {
    // Default to stdin if no file specified
    let input_path = file.unwrap_or("-");

    // Read input
    let source = match read_input(input_path) {
        Ok(s) => s,
        Err(e) => {
            print_error("Error reading input", &e.to_string(), use_colors);
            return ExitCode::FAILURE;
        }
    };

    // Compile
    let score =
        match compile_with_key_policy(&source, key_policy.map(Into::into).unwrap_or_default()) {
            Ok(s) => s,
            Err(e) => {
                print_error("Compilation error", &e.to_string(), use_colors);
                return ExitCode::FAILURE;
            }
        };

    // Generate output based on target
    let output_content = match target {
        OutputTarget::MusicXml => match emit(&score) {
            Ok(x) => x,
            Err(e) => {
                print_error("MusicXML generation error", &e.to_string(), use_colors);
                return ExitCode::FAILURE;
            }
        },
        OutputTarget::LilyPond => {
            print_error(
                "Error",
                "LilyPond output is not yet implemented",
                use_colors,
            );
            return ExitCode::FAILURE;
        }
    };

    // Write output
    output_status(write_output(output, &output_content), use_colors)
}

/// Check command
fn cmd_check(file: Option<&str>, use_colors: bool) -> ExitCode {
    // Default to stdin if no file specified
    let input_path = file.unwrap_or("-");

    // Read input
    let source = match read_input(input_path) {
        Ok(s) => s,
        Err(e) => {
            print_error("Error reading input", &e.to_string(), use_colors);
            return ExitCode::FAILURE;
        }
    };

    // Check
    match check(&source) {
        Ok(()) => {
            let ok = if use_colors {
                "OK".green().to_string()
            } else {
                String::from("OK")
            };
            output_status(
                write_output(None, &format!("{ok}: {input_path} is valid\n")),
                use_colors,
            )
        }
        Err(e) => {
            if use_colors {
                eprintln!("{} in {}: {}", "Error".red(), input_path, e);
            } else {
                eprintln!("Error in {}: {}", input_path, e);
            }
            ExitCode::FAILURE
        }
    }
}

/// Import command - convert MusicXML to Fermata Lisp
fn cmd_import(
    file: Option<&str>,
    output: Option<&str>,
    format: ImportFormat,
    key_policy: Option<CliKeyPolicy>,
    use_colors: bool,
) -> ExitCode {
    if matches!(format, ImportFormat::Structural) && key_policy.is_some() {
        print_error(
            "Error",
            "--key-policy cannot be used with --format structural",
            use_colors,
        );
        return ExitCode::FAILURE;
    }

    // Default to stdin if no file specified
    let input_path = file.unwrap_or("-");

    // Read input
    let xml = match read_input(input_path) {
        Ok(s) => s,
        Err(e) => {
            print_error("Error reading input", &e.to_string(), use_colors);
            return ExitCode::FAILURE;
        }
    };

    // Parse MusicXML
    let score = match parse(&xml) {
        Ok(s) => s,
        Err(e) => {
            print_error("MusicXML parse error", &e.to_string(), use_colors);
            return ExitCode::FAILURE;
        }
    };

    let output_content = match format {
        ImportFormat::Structural => print_sexpr(&score.to_sexpr()),
        ImportFormat::Fermata => {
            match import::editable(&score, &xml, key_policy.map(Into::into).unwrap_or_default()) {
                Ok(source) => source,
                Err(reason) => {
                    print_error(
                        "Cannot import as editable Fermata",
                        &format!("{reason}. Use --format structural to inspect the parsed score."),
                        use_colors,
                    );
                    return ExitCode::FAILURE;
                }
            }
        }
    };

    // Write output
    output_status(write_output(output, &output_content), use_colors)
}

/// Read input from file or stdin
fn read_input(path: &str) -> io::Result<String> {
    if path == "-" {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer)?;
        Ok(buffer)
    } else {
        fs::read_to_string(path)
    }
}

/// Write output to file or stdout
fn write_output(path: Option<&str>, content: &str) -> io::Result<()> {
    match path {
        Some("-") | None => write_stdout(content.as_bytes()),
        Some(p) => {
            // Create parent directories if needed
            if let Some(parent) = Path::new(p).parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent)?;
                }
            }
            fs::write(p, content)
        }
    }
}

fn output_status(result: io::Result<()>, use_colors: bool) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            print_error("Error writing output", &e.to_string(), use_colors);
            ExitCode::FAILURE
        }
    }
}

fn write_stdout(bytes: &[u8]) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    match stdout.write_all(bytes).and_then(|()| stdout.flush()) {
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}
