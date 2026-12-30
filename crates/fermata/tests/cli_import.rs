//! Public CLI contract for editable import and the structural fallback.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fermata"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn success(args: &[&str], input: &str) -> String {
    let out = run(args, input);
    assert!(out.status.success(), "{args:?} {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

const SCORE: &str = r#"(score :title "Étude" :composer "Duncan"
    (part :id "Bass" :name "Bassoon" :abbr "Bsn."
        (measure (note fs4 :q))))"#;

fn round_trip(source: &str) -> String {
    let xml = success(&["compile"], source);
    let imported = success(&["import"], &xml);
    success(&["check"], &imported);
    let again = success(&["compile"], &imported);
    assert_eq!(xml, again);
    assert_eq!(
        fermata::musicxml::parse(&xml).unwrap(),
        fermata::musicxml::parse(&again).unwrap()
    );
    imported
}

#[test]
fn test_import_named_part_editable() {
    let text = round_trip(SCORE);
    for field in [
        "Étude",
        "Duncan",
        "Bass",
        "Bassoon",
        "Bsn.",
        "(note fs4 :q)",
    ] {
        assert!(text.contains(field), "{text}");
    }
}

#[test]
fn test_import_scale_preserves_measure_order() {
    let text = round_trip(
        r#"(score :title "C Major Scale" :composer "Anonymous"
        (part :id "P1" :name "Piano"
        (measure (note c4 :q) (note d4 :q) (note e4 :q) (note f4 :q))
        (measure (note g4 :q) (note a4 :q) (note b4 :q) (note c5 :q))))"#,
    );
    assert_eq!(text.matches("(measure").count(), 2);
    assert_eq!(text.matches("(note ").count(), 8);
}

#[test]
fn test_import_chord_rest_and_mark_preserved() {
    round_trip(
        "(score (part :piano (measure (time 3 4) (clef :bass) (chord (c3 e3 g3) :q) (rest :q) (note d3 :q :staccato))))",
    );
}

#[test]
fn test_import_structural_matches_printer() {
    use fermata::sexpr::{ToSexpr, print_sexpr};
    let xml = success(&["compile"], SCORE);
    let dump = success(&["import", "--format", "structural"], &xml);
    assert_eq!(
        dump.trim_end(),
        print_sexpr(&fermata::musicxml::parse(&xml).unwrap().to_sexpr())
    );
}

#[test]
fn test_import_unrepresentable_preserves_destination() {
    let xml = success(&["compile"], SCORE);
    let dest = std::env::temp_dir().join(format!("fermata-import-{}.fm", std::process::id()));
    let mut file = std::fs::File::create_new(&dest).unwrap();
    file.write_all(b"existing").unwrap();
    drop(file);
    for changed in [
        xml.replace("<note>", r#"<note default-x="20">"#),
        xml.replace("<duration>960", "<duration>959"),
        xml.replace("</measure>", "<harmony/></measure>"),
    ] {
        assert_ne!(changed, xml);
        let out = run(&["import", "-o", dest.to_str().unwrap()], &changed);
        assert!(!out.status.success(), "{out:?}");
        assert!(out.stdout.is_empty());
        assert_eq!(std::fs::read(&dest).unwrap(), b"existing");
    }
    std::fs::remove_file(dest).unwrap();
}

#[test]
fn test_import_divisions_exact_rescaling() {
    let xml = success(&["compile"], SCORE);
    let source = xml
        .replace("<divisions>960", "<divisions>12")
        .replace("<duration>960", "<duration>12");
    let editable = success(&["import"], &source);
    assert_eq!(success(&["compile"], &editable), xml);
    let off = source.replace("<duration>12", "<duration>11");
    let result = run(&["import"], &off);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("duration"));
    assert!(result.stdout.is_empty());
}

#[test]
fn test_import_escaped_metadata_and_rhythm_preserved() {
    let text = round_trip(
        r#"(score :title "A & B" :composer "The \"Composer\"" (part :piano
        (measure (note bb3 :q.) (tuplet 3:2 (note c4 :8) (note d4 :8) (note e4 :8)))))"#,
    );
    assert!(text.contains("A & B"));
    assert!(text.contains("bb3 :q."));
    assert!(text.contains("(tuplet 3:2"));
}

#[test]
fn test_import_help_describes_both_formats() {
    let help = success(&["import", "--help"], "");
    for option in ["--format", "fermata", "structural", "inspection"] {
        assert!(help.contains(option), "{help}");
    }
}

#[test]
fn test_import_incomplete_or_overlapping_tuplet_is_rejected() {
    let xml = success(
        &["compile"],
        "(score (part :piano (measure (tuplet 3:2 (note c4 :8) (note d4 :8) (note e4 :8)))))",
    );
    for kind in ["start", "stop"] {
        let bad = xml
            .replace("type=\"stop\"", &format!("type=\"{kind}\""))
            .replace("type=\"start\"", &format!("type=\"{kind}\""));
        assert_ne!(bad, xml);
        let result = run(&["import"], &bad);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("tuplet"));
    }
}

#[test]
fn test_compile_and_import_explicit_only_round_trip() {
    let xml = success(&["compile", "--key-policy", "explicit-only"], SCORE);
    assert!(!xml.contains("<key"));
    let legacy = success(&["compile"], SCORE);
    assert!(legacy.contains("<key"));
    assert_eq!(
        legacy,
        success(&["compile", "--key-policy", "default-to-c-major"], SCORE)
    );
    let imported = success(&["import", "--key-policy", "explicit-only"], &xml);
    assert_eq!(
        xml,
        success(&["compile", "--key-policy", "explicit-only"], &imported)
    );
    let rejected = run(&["import"], &xml);
    assert!(!rejected.status.success());
    assert!(rejected.stdout.is_empty());
}

#[test]
fn test_import_structural_rejects_explicit_policy_without_writing() {
    let xml = success(&["compile"], SCORE);
    let unsupported = xml.replace("</measure>", "<harmony/></measure>");
    assert_ne!(unsupported, xml);
    assert!(!success(&["import", "--format", "structural"], &unsupported).is_empty());
    let dest =
        std::env::temp_dir().join(format!("fermata-policy-import-{}.fm", std::process::id()));
    let mut file = std::fs::File::create_new(&dest).unwrap();
    file.write_all(b"existing").unwrap();
    drop(file);
    for policy in ["explicit-only", "default-to-c-major"] {
        let out = run(
            &[
                "import",
                "--format",
                "structural",
                "--key-policy",
                policy,
                "-o",
                dest.to_str().unwrap(),
            ],
            &unsupported,
        );
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains("--key-policy"));
        assert_eq!(std::fs::read(&dest).unwrap(), b"existing");
    }
    std::fs::remove_file(dest).unwrap();
}

#[test]
fn test_import_explicit_only_rejects_lossy_xml() {
    let xml = success(&["compile", "--key-policy", "explicit-only"], SCORE);
    for changed in [
        xml.replace("<note>", r#"<note default-x="20">"#),
        xml.replace("<duration>960", "<duration>959"),
        xml.replace("</measure>", "<harmony/></measure>"),
    ] {
        assert_ne!(changed, xml);
        let out = run(&["import", "--key-policy", "explicit-only"], &changed);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn test_key_policy_help_and_invalid_values() {
    for command in ["compile", "import"] {
        let help = success(&[command, "--help"], "");
        for value in ["--key-policy", "explicit-only", "default-to-c-major"] {
            assert!(help.contains(value), "{help}");
        }
        let out = run(&[command, "--key-policy", "unknown"], "");
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains("unknown"));
    }
}

#[test]
fn test_key_policy_file_input_and_output_round_trip() {
    let dir = std::env::temp_dir().join(format!("fermata-policy-files-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let source = dir.join("score.fm");
    let xml = dir.join("score.xml");
    let imported = dir.join("imported.fm");
    std::fs::write(&source, SCORE).unwrap();
    let out = run(
        &[
            "compile",
            source.to_str().unwrap(),
            "--key-policy",
            "explicit-only",
            "-o",
            xml.to_str().unwrap(),
        ],
        "",
    );
    assert!(out.status.success(), "{out:?}");
    let out = run(
        &[
            "import",
            xml.to_str().unwrap(),
            "--key-policy",
            "explicit-only",
            "-o",
            imported.to_str().unwrap(),
        ],
        "",
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        std::fs::read_to_string(&xml).unwrap(),
        success(
            &["compile", "--key-policy", "explicit-only"],
            &std::fs::read_to_string(&imported).unwrap()
        )
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn test_compile_explicit_only_mid_measure_key_stays_between_notes() {
    let xml = success(
        &["compile", "--key-policy", "explicit-only"],
        "(score (part :piano (measure (note d4 :h) (key g :major) (note d4 :h))))",
    );
    let notes: Vec<_> = xml
        .match_indices("<note>")
        .map(|(offset, _)| offset)
        .collect();
    let keys: Vec<_> = xml
        .match_indices("<key>")
        .map(|(offset, _)| offset)
        .collect();
    assert_eq!(notes.len(), 2);
    assert_eq!(keys.len(), 1);
    assert!(notes[0] < keys[0] && keys[0] < notes[1]);
}
