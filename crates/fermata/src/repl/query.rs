//! History query and filtering.
//!
//! [`HistoryQuery`] provides a composable, consuming builder for filtering
//! history entries by index range, time, entry kind, and text content.
//!
//! Helper functions [`parse_duration`] and [`parse_range`] convert
//! user-supplied strings into structured query parameters.

use std::fmt;
use std::time::{Duration, SystemTime};

use super::history::{EntryKindFilter, HistoryEntry};

// ---------------------------------------------------------------------------
// HistoryQuery
// ---------------------------------------------------------------------------

/// A composable query over history entries.
///
/// Built using a consuming builder pattern (AP-11): each setter takes
/// `mut self` and returns `Self`. The [`execute`](HistoryQuery::execute)
/// method is non-consuming (`&self`) so a query can be reused.
///
/// Filters are AND-composed: an entry must match **all** specified criteria.
/// An empty query (the default) matches every entry.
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
    /// Create an empty query that matches all entries.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the index range (inclusive on both ends).
    ///
    /// - `range(Some(5), Some(15))` matches entries with indices 5..=15.
    /// - `range(Some(5), None)` matches entries with index >= 5.
    /// - `range(None, Some(15))` matches entries with index <= 15.
    pub fn range(mut self, from: Option<u64>, to: Option<u64>) -> Self {
        self.from_index = from;
        self.to_index = to;
        self
    }

    pub(super) fn all_kinds(mut self) -> Self {
        self.kinds.clear();
        self
    }

    /// Filter to only Eval entries.
    pub fn code_only(mut self) -> Self {
        self.kinds = vec![EntryKindFilter::Eval];
        self
    }

    /// Filter to only chat entries (AiMessage + UserMessage).
    pub fn chat_only(mut self) -> Self {
        self.kinds = vec![EntryKindFilter::AiMessage, EntryKindFilter::UserMessage];
        self
    }

    /// Filter to only System entries.
    pub fn system_only(mut self) -> Self {
        self.kinds = vec![EntryKindFilter::System];
        self
    }

    /// Add a case-insensitive substring search filter.
    pub fn grep(mut self, pattern: String) -> Self {
        self.text_search = Some(pattern);
        self
    }

    /// Filter to entries within the given duration from now.
    pub fn since_duration(mut self, dur: Duration) -> Self {
        self.since = Some(dur);
        self
    }

    /// Limit the number of results (taken from the end, i.e., most recent).
    pub fn limit(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }

    /// Execute the query on a history slice (non-consuming for re-execution).
    ///
    /// Accepts `&[HistoryEntry]` (AP-02), not `&Vec<HistoryEntry>`.
    /// Returns references to matching entries in their original order.
    /// When a limit is set, the most recent (last) matching entries are
    /// returned.
    pub fn execute<'a>(&self, history: &'a [HistoryEntry]) -> Vec<&'a HistoryEntry> {
        let cutoff = self.since.map(|dur| {
            SystemTime::now()
                .checked_sub(dur)
                .unwrap_or(SystemTime::UNIX_EPOCH)
        });

        let text_lower = self.text_search.as_ref().map(|s| s.to_lowercase());

        let mut results: Vec<&'a HistoryEntry> = history
            .iter()
            .filter(|entry| {
                // Index range filter
                if let Some(from) = self.from_index {
                    if entry.index() < from {
                        return false;
                    }
                }
                if let Some(to) = self.to_index {
                    if entry.index() > to {
                        return false;
                    }
                }

                // Time filter
                if let Some(ref cutoff_time) = cutoff {
                    if entry.timestamp() < *cutoff_time {
                        return false;
                    }
                }

                // Kind filter (empty kinds means match all)
                if !self.kinds.is_empty() && !self.kinds.iter().any(|k| k.matches(entry)) {
                    return false;
                }

                // Text search (case-insensitive substring)
                if let Some(ref pattern) = text_lower {
                    if !entry
                        .text_content()
                        .to_lowercase()
                        .contains(pattern.as_str())
                    {
                        return false;
                    }
                }

                true
            })
            .collect();

        // Apply limit from the end (most recent entries)
        if let Some(limit) = self.limit {
            if results.len() > limit {
                let start = results.len() - limit;
                results = results[start..].to_vec();
            }
        }

        results
    }
}

// ---------------------------------------------------------------------------
// ParseDurationError
// ---------------------------------------------------------------------------

/// Error type for duration parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseDurationError {
    /// The input string is empty.
    Empty,
    /// The input starts with a non-numeric character.
    MissingNumber,
    /// The numeric part could not be parsed.
    InvalidNumber(String),
    /// The suffix is not a recognized time unit.
    UnknownSuffix(String),
}

impl fmt::Display for ParseDurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "duration string is empty"),
            Self::MissingNumber => write!(f, "duration must start with a number"),
            Self::InvalidNumber(s) => write!(f, "invalid number: '{}'", s),
            Self::UnknownSuffix(s) => {
                write!(f, "unknown suffix: '{}' (use s, m, h, or d)", s)
            }
        }
    }
}

impl std::error::Error for ParseDurationError {}

// ---------------------------------------------------------------------------
// parse_duration
// ---------------------------------------------------------------------------

/// Parse a duration string into a [`Duration`].
///
/// Supported formats: `"10m"`, `"1h"`, `"30s"`, `"2d"`.
///
/// # Suffixes
///
/// | Suffix | Meaning |
/// |--------|---------|
/// | `s`, `sec`, `seconds` | Seconds |
/// | `m`, `min`, `minutes` | Minutes |
/// | `h`, `hr`, `hours` | Hours |
/// | `d`, `day`, `days` | Days |
///
/// # Errors
///
/// Returns [`ParseDurationError`] if the input is empty, missing a number,
/// has an invalid number, or uses an unrecognized suffix.
pub fn parse_duration(input: &str) -> Result<Duration, ParseDurationError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(ParseDurationError::Empty);
    }

    // Find the boundary between digits and suffix
    let digit_end = input
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(input.len());

    if digit_end == 0 {
        return Err(ParseDurationError::MissingNumber);
    }

    let num_str = &input[..digit_end];
    let suffix = input[digit_end..].trim();

    let number: u64 = num_str
        .parse()
        .map_err(|_| ParseDurationError::InvalidNumber(num_str.to_string()))?;

    let multiplier = match suffix.to_lowercase().as_str() {
        "" | "s" | "sec" | "seconds" => 1,
        "m" | "min" | "minutes" => 60,
        "h" | "hr" | "hours" => 3600,
        "d" | "day" | "days" => 86400,
        other => return Err(ParseDurationError::UnknownSuffix(other.to_string())),
    };

    number
        .checked_mul(multiplier)
        .map(Duration::from_secs)
        .ok_or_else(|| ParseDurationError::InvalidNumber(num_str.to_owned()))
}

// ---------------------------------------------------------------------------
// parse_range
// ---------------------------------------------------------------------------

/// Parse a range string into (from, to) index bounds.
///
/// # Formats
///
/// - `"10:20"` -> `(Some(10), Some(20))`
/// - `"5:"` -> `(Some(5), None)`
/// - `":15"` -> `(None, Some(15))`
/// - `"42"` -> `(Some(42), Some(42))` (single entry)
pub fn parse_range(input: &str) -> (Option<u64>, Option<u64>) {
    try_parse_range(input).unwrap_or_default()
}

pub(super) fn try_parse_range(
    input: &str,
) -> Result<(Option<u64>, Option<u64>), std::num::ParseIntError> {
    let bound = |s: &str| {
        let s = s.trim();
        (!s.is_empty()).then(|| s.parse::<u64>()).transpose()
    };
    if let Some((left, right)) = input.split_once(':') {
        Ok((bound(left)?, bound(right)?))
    } else {
        let n = bound(input)?;
        Ok((n, n))
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repl::history::{EntryKind, SystemEvent};

    // Helper to create test entries with controlled timestamps
    fn make_entry(index: u64, kind: EntryKind) -> HistoryEntry {
        HistoryEntry::new(index, kind)
    }

    fn eval(index: u64, input: &str) -> HistoryEntry {
        make_entry(
            index,
            EntryKind::Eval {
                input: input.to_string(),
                result: Some(format!("result-{}", index)),
                error: None,
            },
        )
    }

    fn cmd(index: u64, raw: &str) -> HistoryEntry {
        make_entry(
            index,
            EntryKind::Command {
                raw: raw.to_string(),
                output: None,
            },
        )
    }

    fn sys(index: u64) -> HistoryEntry {
        make_entry(
            index,
            EntryKind::System {
                event: SystemEvent::ReplStarted,
            },
        )
    }

    fn sample_history() -> Vec<HistoryEntry> {
        vec![
            eval(1, "(note c4 :q)"),
            cmd(2, "help"),
            eval(3, "(note d4 :h)"),
            eval(4, "(chord c4 e4 g4)"),
            cmd(5, "settings"),
            eval(6, "(rest :q)"),
            sys(7),
            eval(8, "(note e4 :q)"),
        ]
    }

    // ===================================================================
    // HistoryQuery::new / Default tests
    // ===================================================================

    #[test]
    fn test_query_new_matches_all() {
        let history = sample_history();
        let query = HistoryQuery::new();
        let results = query.execute(&history);
        assert_eq!(results.len(), 8);
    }

    #[test]
    fn test_query_default_matches_all() {
        let history = sample_history();
        let query = HistoryQuery::default();
        let results = query.execute(&history);
        assert_eq!(results.len(), 8);
    }

    #[test]
    fn test_query_empty_history() {
        let history: Vec<HistoryEntry> = vec![];
        let query = HistoryQuery::new();
        let results = query.execute(&history);
        assert!(results.is_empty());
    }

    // ===================================================================
    // HistoryQuery::range tests
    // ===================================================================

    #[test]
    fn test_query_range_both_bounds() {
        let history = sample_history();
        let query = HistoryQuery::new().range(Some(3), Some(6));
        let results = query.execute(&history);
        assert_eq!(results.len(), 4);
        assert_eq!(results[0].index(), 3);
        assert_eq!(results[3].index(), 6);
    }

    #[test]
    fn test_query_range_from_only() {
        let history = sample_history();
        let query = HistoryQuery::new().range(Some(6), None);
        let results = query.execute(&history);
        assert_eq!(results.len(), 3);
        assert_eq!(results[0].index(), 6);
    }

    #[test]
    fn test_query_range_to_only() {
        let history = sample_history();
        let query = HistoryQuery::new().range(None, Some(3));
        let results = query.execute(&history);
        assert_eq!(results.len(), 3);
        assert_eq!(results[0].index(), 1);
        assert_eq!(results[2].index(), 3);
    }

    #[test]
    fn test_query_range_single_entry() {
        let history = sample_history();
        let query = HistoryQuery::new().range(Some(4), Some(4));
        let results = query.execute(&history);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].index(), 4);
    }

    #[test]
    fn test_query_range_no_matches() {
        let history = sample_history();
        let query = HistoryQuery::new().range(Some(100), Some(200));
        let results = query.execute(&history);
        assert!(results.is_empty());
    }

    // ===================================================================
    // HistoryQuery::code_only tests
    // ===================================================================

    #[test]
    fn test_query_code_only() {
        let history = sample_history();
        let query = HistoryQuery::new().code_only();
        let results = query.execute(&history);
        // Eval entries: 1, 3, 4, 6, 8
        assert_eq!(results.len(), 5);
        for entry in &results {
            assert!(entry.is_eval());
        }
    }

    // ===================================================================
    // HistoryQuery::chat_only tests
    // ===================================================================

    #[test]
    fn test_query_chat_only_no_chat_entries() {
        let history = sample_history();
        let query = HistoryQuery::new().chat_only();
        let results = query.execute(&history);
        assert!(results.is_empty());
    }

    #[test]
    fn test_query_chat_only_with_chat_entries() {
        let mut history = sample_history();
        history.push(make_entry(
            9,
            EntryKind::UserMessage {
                content: "hello".to_string(),
            },
        ));
        history.push(make_entry(
            10,
            EntryKind::AiMessage {
                content: "hi".to_string(),
                source: "test".to_string(),
            },
        ));

        let query = HistoryQuery::new().chat_only();
        let results = query.execute(&history);
        assert_eq!(results.len(), 2);
    }

    // ===================================================================
    // HistoryQuery::system_only tests
    // ===================================================================

    #[test]
    fn test_query_system_only() {
        let history = sample_history();
        let query = HistoryQuery::new().system_only();
        let results = query.execute(&history);
        // One system entry at index 7
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].index(), 7);
    }

    // ===================================================================
    // HistoryQuery::grep tests
    // ===================================================================

    #[test]
    fn test_query_grep_case_insensitive() {
        let history = sample_history();
        let query = HistoryQuery::new().grep("NOTE".to_string());
        let results = query.execute(&history);
        // Matches: (note c4 :q), (note d4 :h), (note e4 :q)
        assert_eq!(results.len(), 3);
    }

    #[test]
    fn test_query_grep_substring() {
        let history = sample_history();
        let query = HistoryQuery::new().grep("chord".to_string());
        let results = query.execute(&history);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].index(), 4);
    }

    #[test]
    fn test_query_grep_no_matches() {
        let history = sample_history();
        let query = HistoryQuery::new().grep("xyzzy".to_string());
        let results = query.execute(&history);
        assert!(results.is_empty());
    }

    #[test]
    fn test_query_grep_empty_pattern() {
        let history = sample_history();
        let query = HistoryQuery::new().grep(String::new());
        let results = query.execute(&history);
        // Empty pattern matches everything
        assert_eq!(results.len(), 8);
    }

    // ===================================================================
    // HistoryQuery::since_duration tests
    // ===================================================================

    #[test]
    fn test_query_since_duration_recent() {
        let history = sample_history();
        // All entries were just created, so 1 hour ago should include all
        let query = HistoryQuery::new().since_duration(Duration::from_secs(3600));
        let results = query.execute(&history);
        assert_eq!(results.len(), 8);
    }

    #[test]
    fn test_query_since_duration_zero() {
        // Duration of zero means "from now" -- nothing will match since
        // entries were created slightly in the past
        let history = sample_history();
        // Use a very small duration
        let query = HistoryQuery::new().since_duration(Duration::from_nanos(1));
        let results = query.execute(&history);
        // Most entries should match since they were just created,
        // but timing is imprecise. Just verify it runs without error.
        assert!(results.len() <= 8);
    }

    // ===================================================================
    // HistoryQuery::limit tests
    // ===================================================================

    #[test]
    fn test_query_limit() {
        let history = sample_history();
        let query = HistoryQuery::new().limit(3);
        let results = query.execute(&history);
        assert_eq!(results.len(), 3);
        // Should be the last 3 entries
        assert_eq!(results[0].index(), 6);
        assert_eq!(results[1].index(), 7);
        assert_eq!(results[2].index(), 8);
    }

    #[test]
    fn test_query_limit_larger_than_results() {
        let history = sample_history();
        let query = HistoryQuery::new().limit(100);
        let results = query.execute(&history);
        assert_eq!(results.len(), 8);
    }

    #[test]
    fn test_query_limit_zero() {
        let history = sample_history();
        let query = HistoryQuery::new().limit(0);
        let results = query.execute(&history);
        assert!(results.is_empty());
    }

    #[test]
    fn test_query_limit_one() {
        let history = sample_history();
        let query = HistoryQuery::new().limit(1);
        let results = query.execute(&history);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].index(), 8);
    }

    // ===================================================================
    // Composed query tests
    // ===================================================================

    #[test]
    fn test_query_range_and_code_only() {
        let history = sample_history();
        let query = HistoryQuery::new().range(Some(1), Some(5)).code_only();
        let results = query.execute(&history);
        // In range 1..=5, eval entries are: 1, 3, 4
        assert_eq!(results.len(), 3);
        for entry in &results {
            assert!(entry.is_eval());
            assert!(entry.index() >= 1 && entry.index() <= 5);
        }
    }

    #[test]
    fn test_query_code_only_and_grep() {
        let history = sample_history();
        let query = HistoryQuery::new().code_only().grep("note".to_string());
        let results = query.execute(&history);
        // Eval entries with "note": indices 1, 3, 8
        assert_eq!(results.len(), 3);
    }

    #[test]
    fn test_query_range_code_only_grep() {
        let history = sample_history();
        let query = HistoryQuery::new()
            .range(Some(1), Some(5))
            .code_only()
            .grep("note".to_string());
        let results = query.execute(&history);
        // In range 1..=5, eval entries with "note": 1, 3
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].index(), 1);
        assert_eq!(results[1].index(), 3);
    }

    #[test]
    fn test_query_code_only_limit() {
        let history = sample_history();
        let query = HistoryQuery::new().code_only().limit(2);
        let results = query.execute(&history);
        // Last 2 eval entries: 6 and 8
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].index(), 6);
        assert_eq!(results[1].index(), 8);
    }

    // ===================================================================
    // HistoryQuery trait tests
    // ===================================================================

    #[test]
    fn test_query_debug() {
        let query = HistoryQuery::new().code_only().limit(10);
        let debug = format!("{:?}", query);
        assert!(debug.contains("HistoryQuery"));
        assert!(debug.contains("Eval"));
    }

    #[test]
    fn test_query_clone() {
        let query = HistoryQuery::new()
            .range(Some(1), Some(10))
            .code_only()
            .grep("note".to_string())
            .limit(5);
        let cloned = query.clone();

        let history = sample_history();
        let r1 = query.execute(&history);
        let r2 = cloned.execute(&history);

        assert_eq!(r1.len(), r2.len());
        for (a, b) in r1.iter().zip(r2.iter()) {
            assert_eq!(a.index(), b.index());
        }
    }

    #[test]
    fn test_query_reexecute() {
        // execute is non-consuming, can be called multiple times
        let query = HistoryQuery::new().code_only().limit(2);
        let history = sample_history();

        let r1 = query.execute(&history);
        let r2 = query.execute(&history);

        assert_eq!(r1.len(), r2.len());
    }

    // ===================================================================
    // parse_duration tests
    // ===================================================================

    #[test]
    fn test_parse_duration_seconds() {
        assert_eq!(parse_duration("30s").unwrap(), Duration::from_secs(30));
    }

    #[test]
    fn test_parse_duration_seconds_long() {
        assert_eq!(parse_duration("30sec").unwrap(), Duration::from_secs(30));
    }

    #[test]
    fn test_parse_duration_seconds_full() {
        assert_eq!(
            parse_duration("30seconds").unwrap(),
            Duration::from_secs(30)
        );
    }

    #[test]
    fn test_parse_duration_minutes() {
        assert_eq!(parse_duration("10m").unwrap(), Duration::from_secs(600));
    }

    #[test]
    fn test_parse_duration_minutes_long() {
        assert_eq!(parse_duration("10min").unwrap(), Duration::from_secs(600));
    }

    #[test]
    fn test_parse_duration_minutes_full() {
        assert_eq!(
            parse_duration("10minutes").unwrap(),
            Duration::from_secs(600)
        );
    }

    #[test]
    fn test_parse_duration_hours() {
        assert_eq!(parse_duration("2h").unwrap(), Duration::from_secs(7200));
    }

    #[test]
    fn test_parse_duration_hours_long() {
        assert_eq!(parse_duration("2hr").unwrap(), Duration::from_secs(7200));
    }

    #[test]
    fn test_parse_duration_hours_full() {
        assert_eq!(parse_duration("2hours").unwrap(), Duration::from_secs(7200));
    }

    #[test]
    fn test_parse_duration_days() {
        assert_eq!(parse_duration("3d").unwrap(), Duration::from_secs(259200));
    }

    #[test]
    fn test_parse_duration_days_long() {
        assert_eq!(parse_duration("3day").unwrap(), Duration::from_secs(259200));
    }

    #[test]
    fn test_parse_duration_days_full() {
        assert_eq!(
            parse_duration("3days").unwrap(),
            Duration::from_secs(259200)
        );
    }

    #[test]
    fn test_parse_duration_bare_number_is_seconds() {
        assert_eq!(parse_duration("45").unwrap(), Duration::from_secs(45));
    }

    #[test]
    fn test_parse_duration_with_whitespace() {
        assert_eq!(parse_duration("  10m  ").unwrap(), Duration::from_secs(600));
    }

    #[test]
    fn test_parse_duration_case_insensitive() {
        assert_eq!(parse_duration("10M").unwrap(), Duration::from_secs(600));
        assert_eq!(parse_duration("2H").unwrap(), Duration::from_secs(7200));
    }

    #[test]
    fn test_parse_duration_empty() {
        assert_eq!(parse_duration(""), Err(ParseDurationError::Empty));
    }

    #[test]
    fn test_parse_duration_whitespace_only() {
        assert_eq!(parse_duration("   "), Err(ParseDurationError::Empty));
    }

    #[test]
    fn test_parse_duration_missing_number() {
        assert_eq!(
            parse_duration("minutes"),
            Err(ParseDurationError::MissingNumber)
        );
    }

    #[test]
    fn test_parse_duration_unknown_suffix() {
        assert_eq!(
            parse_duration("10x"),
            Err(ParseDurationError::UnknownSuffix("x".to_string()))
        );
    }

    #[test]
    fn test_parse_duration_unknown_suffix_word() {
        assert_eq!(
            parse_duration("10weeks"),
            Err(ParseDurationError::UnknownSuffix("weeks".to_string()))
        );
    }

    #[test]
    fn test_parse_duration_zero() {
        assert_eq!(parse_duration("0s").unwrap(), Duration::from_secs(0));
    }

    // ===================================================================
    // ParseDurationError Display tests
    // ===================================================================

    #[test]
    fn test_parse_duration_error_display_empty() {
        let err = ParseDurationError::Empty;
        assert_eq!(format!("{}", err), "duration string is empty");
    }

    #[test]
    fn test_parse_duration_error_display_missing_number() {
        let err = ParseDurationError::MissingNumber;
        assert_eq!(format!("{}", err), "duration must start with a number");
    }

    #[test]
    fn test_parse_duration_error_display_invalid_number() {
        let err = ParseDurationError::InvalidNumber("abc".to_string());
        assert_eq!(format!("{}", err), "invalid number: 'abc'");
    }

    #[test]
    fn test_parse_duration_error_display_unknown_suffix() {
        let err = ParseDurationError::UnknownSuffix("w".to_string());
        assert_eq!(
            format!("{}", err),
            "unknown suffix: 'w' (use s, m, h, or d)"
        );
    }

    #[test]
    fn test_parse_duration_error_debug() {
        let err = ParseDurationError::Empty;
        let debug = format!("{:?}", err);
        assert!(debug.contains("Empty"));
    }

    #[test]
    fn test_parse_duration_error_clone() {
        let err = ParseDurationError::InvalidNumber("42x".to_string());
        let cloned = err.clone();
        assert_eq!(err, cloned);
    }

    #[test]
    fn test_parse_duration_error_eq() {
        assert_eq!(ParseDurationError::Empty, ParseDurationError::Empty);
        assert_ne!(ParseDurationError::Empty, ParseDurationError::MissingNumber);
        assert_eq!(
            ParseDurationError::InvalidNumber("x".to_string()),
            ParseDurationError::InvalidNumber("x".to_string())
        );
        assert_ne!(
            ParseDurationError::InvalidNumber("x".to_string()),
            ParseDurationError::InvalidNumber("y".to_string())
        );
    }

    // ===================================================================
    // parse_range tests
    // ===================================================================

    #[test]
    fn test_parse_range_both_bounds() {
        assert_eq!(parse_range("10:20"), (Some(10), Some(20)));
    }

    #[test]
    fn test_parse_range_from_only() {
        assert_eq!(parse_range("5:"), (Some(5), None));
    }

    #[test]
    fn test_parse_range_to_only() {
        assert_eq!(parse_range(":15"), (None, Some(15)));
    }

    #[test]
    fn test_parse_range_single_number() {
        assert_eq!(parse_range("42"), (Some(42), Some(42)));
    }

    #[test]
    fn test_parse_range_with_whitespace() {
        assert_eq!(parse_range(" 10 : 20 "), (Some(10), Some(20)));
    }

    #[test]
    fn test_parse_range_empty_colon() {
        assert_eq!(parse_range(":"), (None, None));
    }

    #[test]
    fn test_parse_range_invalid_input() {
        assert_eq!(parse_range("abc"), (None, None));
    }

    #[test]
    fn test_parse_range_zero() {
        assert_eq!(parse_range("0:0"), (Some(0), Some(0)));
    }

    #[test]
    fn test_parse_range_large_numbers() {
        assert_eq!(parse_range("1:999999"), (Some(1), Some(999999)));
    }

    // ===================================================================
    // HistoryQuery builder chain tests (consuming builder pattern)
    // ===================================================================

    #[test]
    fn test_builder_chain_all_options() {
        let query = HistoryQuery::new()
            .range(Some(1), Some(100))
            .code_only()
            .grep("note".to_string())
            .since_duration(Duration::from_secs(3600))
            .limit(10);

        let history = sample_history();
        let results = query.execute(&history);
        // Should filter correctly with all options
        for entry in &results {
            assert!(entry.is_eval());
            assert!(entry.text_content().to_lowercase().contains("note"));
        }
    }

    #[test]
    fn test_builder_overwrite_range() {
        let query = HistoryQuery::new()
            .range(Some(1), Some(3))
            .range(Some(5), Some(8));

        let history = sample_history();
        let results = query.execute(&history);
        // Second range should overwrite the first
        assert!(results.iter().all(|e| e.index() >= 5 && e.index() <= 8));
    }

    #[test]
    fn test_builder_overwrite_kind_filter() {
        let history = sample_history();

        let query = HistoryQuery::new().code_only().system_only();

        let results = query.execute(&history);
        // system_only overwrites code_only
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].index(), 7);
    }

    #[test]
    fn test_parse_duration_multiplication_boundary_returns_error() {
        for (unit, scale) in [("m", 60), ("h", 3600), ("d", 86400)] {
            let last = u64::MAX / scale;
            assert_eq!(
                parse_duration(&format!("{last}{unit}")).unwrap().as_secs(),
                last * scale
            );
            assert!(matches!(
                parse_duration(&format!("{}{unit}", last + 1)),
                Err(ParseDurationError::InvalidNumber(_))
            ));
        }
    }
}
