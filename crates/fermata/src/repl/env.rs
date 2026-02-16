//! Evaluation environment for a REPL session.
//!
//! The `Environment` tracks implicit musical state so that shorthand
//! expressions work correctly during interactive use. Currently only
//! `current_part` is wired up for score accumulation; the remaining
//! fields are infrastructure for future milestones.

/// The evaluation environment for a session.
///
/// Holds implicit musical state that affects how bare expressions
/// (notes, measures, parts) are interpreted during score accumulation.
///
/// # Defaults
///
/// All fields have natural defaults:
/// - `current_part`: `0` (first part)
/// - All `Option` fields: `None`
#[derive(Debug, Clone, Default)]
pub struct Environment {
    /// Index of the current default part (0-based).
    current_part: usize,
    /// Index of the current default measure within the current part.
    /// `None` means "append a new measure."
    current_measure: Option<usize>,
    /// Current default voice.
    current_voice: Option<String>,
    // Implicit musical state (placeholder -- not yet acted upon):
    /// Current key signature state.
    current_key: Option<KeyState>,
    /// Current time signature state.
    current_time: Option<TimeState>,
    /// Current clef state.
    current_clef: Option<ClefState>,
    /// Current tempo (BPM).
    current_tempo: Option<u32>,
}

impl Environment {
    /// Get the index of the current default part.
    pub fn current_part(&self) -> usize {
        self.current_part
    }

    /// Set the current default part index.
    pub fn set_current_part(&mut self, part: usize) {
        self.current_part = part;
    }

    /// Get the current default measure index.
    ///
    /// `None` means "append a new measure" rather than targeting an
    /// existing one.
    pub fn current_measure(&self) -> Option<usize> {
        self.current_measure
    }

    /// Set the current default measure index.
    ///
    /// Pass `None` to indicate "append new measure" semantics.
    pub fn set_current_measure(&mut self, measure: Option<usize>) {
        self.current_measure = measure;
    }

    /// Get the current default voice.
    pub fn current_voice(&self) -> Option<&str> {
        self.current_voice.as_deref()
    }

    /// Set the current default voice.
    ///
    /// Pass `None` to clear the voice default.
    pub fn set_current_voice(&mut self, voice: Option<String>) {
        self.current_voice = voice;
    }

    /// Get the current key signature state.
    pub fn current_key(&self) -> Option<&KeyState> {
        self.current_key.as_ref()
    }

    /// Get the current time signature state.
    pub fn current_time(&self) -> Option<&TimeState> {
        self.current_time.as_ref()
    }

    /// Get the current clef state.
    pub fn current_clef(&self) -> Option<&ClefState> {
        self.current_clef.as_ref()
    }

    /// Get the current tempo (BPM).
    pub fn current_tempo(&self) -> Option<u32> {
        self.current_tempo
    }
}

/// Key signature state.
///
/// Represents a key signature by its position on the circle of fifths
/// and its mode (e.g., "major", "minor").
#[derive(Debug, Clone, PartialEq)]
pub struct KeyState {
    /// Position on the circle of fifths (-7 to +7).
    pub fifths: i8,
    /// Mode name (e.g., "major", "minor").
    pub mode: String,
}

/// Time signature state.
///
/// Represents a time signature as beats and beat type (denominator).
#[derive(Debug, Clone, PartialEq)]
pub struct TimeState {
    /// Number of beats per measure.
    pub beats: u32,
    /// Beat type (denominator, e.g., 4 for quarter note).
    pub beat_type: u32,
}

/// Clef state.
///
/// Represents a clef by its sign and staff line position.
#[derive(Debug, Clone, PartialEq)]
pub struct ClefState {
    /// Clef sign (e.g., "G", "F", "C").
    pub sign: String,
    /// Staff line (1-indexed from bottom).
    pub line: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    // === Default trait tests ===

    #[test]
    fn test_environment_default_current_part_is_zero() {
        let env = Environment::default();
        assert_eq!(env.current_part(), 0);
    }

    #[test]
    fn test_environment_default_current_measure_is_none() {
        let env = Environment::default();
        assert!(env.current_measure().is_none());
    }

    #[test]
    fn test_environment_default_current_voice_is_none() {
        let env = Environment::default();
        assert!(env.current_voice().is_none());
    }

    #[test]
    fn test_environment_default_current_key_is_none() {
        let env = Environment::default();
        assert!(env.current_key().is_none());
    }

    #[test]
    fn test_environment_default_current_time_is_none() {
        let env = Environment::default();
        assert!(env.current_time().is_none());
    }

    #[test]
    fn test_environment_default_current_clef_is_none() {
        let env = Environment::default();
        assert!(env.current_clef().is_none());
    }

    #[test]
    fn test_environment_default_current_tempo_is_none() {
        let env = Environment::default();
        assert!(env.current_tempo().is_none());
    }

    // === Setter/getter round-trip tests ===

    #[test]
    fn test_environment_set_current_part_roundtrip() {
        let mut env = Environment::default();
        env.set_current_part(5);
        assert_eq!(env.current_part(), 5);
    }

    #[test]
    fn test_environment_set_current_measure_some_roundtrip() {
        let mut env = Environment::default();
        env.set_current_measure(Some(3));
        assert_eq!(env.current_measure(), Some(3));
    }

    #[test]
    fn test_environment_set_current_measure_none_roundtrip() {
        let mut env = Environment::default();
        env.set_current_measure(Some(3));
        env.set_current_measure(None);
        assert!(env.current_measure().is_none());
    }

    #[test]
    fn test_environment_set_current_voice_some_roundtrip() {
        let mut env = Environment::default();
        env.set_current_voice(Some("1".to_string()));
        assert_eq!(env.current_voice(), Some("1"));
    }

    #[test]
    fn test_environment_set_current_voice_none_roundtrip() {
        let mut env = Environment::default();
        env.set_current_voice(Some("1".to_string()));
        env.set_current_voice(None);
        assert!(env.current_voice().is_none());
    }

    // === Clone tests ===

    #[test]
    fn test_environment_clone_preserves_state() {
        let mut env = Environment::default();
        env.set_current_part(3);
        env.set_current_measure(Some(7));
        env.set_current_voice(Some("2".to_string()));

        let cloned = env.clone();
        assert_eq!(cloned.current_part(), 3);
        assert_eq!(cloned.current_measure(), Some(7));
        assert_eq!(cloned.current_voice(), Some("2"));
    }

    #[test]
    fn test_environment_clone_is_independent() {
        let mut env = Environment::default();
        env.set_current_part(3);

        let mut cloned = env.clone();
        cloned.set_current_part(10);

        assert_eq!(env.current_part(), 3);
        assert_eq!(cloned.current_part(), 10);
    }

    // === Debug trait tests ===

    #[test]
    fn test_environment_debug_output() {
        let env = Environment::default();
        let debug = format!("{:?}", env);
        assert!(debug.contains("Environment"));
        assert!(debug.contains("current_part"));
    }

    // === KeyState tests ===

    #[test]
    fn test_key_state_equality() {
        let a = KeyState {
            fifths: 0,
            mode: "major".to_string(),
        };
        let b = KeyState {
            fifths: 0,
            mode: "major".to_string(),
        };
        assert_eq!(a, b);
    }

    #[test]
    fn test_key_state_inequality_fifths() {
        let a = KeyState {
            fifths: 0,
            mode: "major".to_string(),
        };
        let b = KeyState {
            fifths: 1,
            mode: "major".to_string(),
        };
        assert_ne!(a, b);
    }

    #[test]
    fn test_key_state_inequality_mode() {
        let a = KeyState {
            fifths: 0,
            mode: "major".to_string(),
        };
        let b = KeyState {
            fifths: 0,
            mode: "minor".to_string(),
        };
        assert_ne!(a, b);
    }

    #[test]
    fn test_key_state_clone() {
        let original = KeyState {
            fifths: -3,
            mode: "minor".to_string(),
        };
        let cloned = original.clone();
        assert_eq!(original, cloned);
    }

    #[test]
    fn test_key_state_debug() {
        let key = KeyState {
            fifths: 2,
            mode: "major".to_string(),
        };
        let debug = format!("{:?}", key);
        assert!(debug.contains("KeyState"));
        assert!(debug.contains("fifths"));
    }

    // === TimeState tests ===

    #[test]
    fn test_time_state_equality() {
        let a = TimeState {
            beats: 4,
            beat_type: 4,
        };
        let b = TimeState {
            beats: 4,
            beat_type: 4,
        };
        assert_eq!(a, b);
    }

    #[test]
    fn test_time_state_inequality() {
        let a = TimeState {
            beats: 4,
            beat_type: 4,
        };
        let b = TimeState {
            beats: 3,
            beat_type: 4,
        };
        assert_ne!(a, b);
    }

    #[test]
    fn test_time_state_clone() {
        let original = TimeState {
            beats: 6,
            beat_type: 8,
        };
        let cloned = original.clone();
        assert_eq!(original, cloned);
    }

    #[test]
    fn test_time_state_debug() {
        let time = TimeState {
            beats: 4,
            beat_type: 4,
        };
        let debug = format!("{:?}", time);
        assert!(debug.contains("TimeState"));
        assert!(debug.contains("beats"));
    }

    // === ClefState tests ===

    #[test]
    fn test_clef_state_equality() {
        let a = ClefState {
            sign: "G".to_string(),
            line: 2,
        };
        let b = ClefState {
            sign: "G".to_string(),
            line: 2,
        };
        assert_eq!(a, b);
    }

    #[test]
    fn test_clef_state_inequality() {
        let a = ClefState {
            sign: "G".to_string(),
            line: 2,
        };
        let b = ClefState {
            sign: "F".to_string(),
            line: 4,
        };
        assert_ne!(a, b);
    }

    #[test]
    fn test_clef_state_clone() {
        let original = ClefState {
            sign: "C".to_string(),
            line: 3,
        };
        let cloned = original.clone();
        assert_eq!(original, cloned);
    }

    #[test]
    fn test_clef_state_debug() {
        let clef = ClefState {
            sign: "G".to_string(),
            line: 2,
        };
        let debug = format!("{:?}", clef);
        assert!(debug.contains("ClefState"));
        assert!(debug.contains("sign"));
    }
}
