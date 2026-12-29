//! End-to-end checks for the binary's standard streams.
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], stdout: Stdio) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fermata"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(stdout)
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if args[0] != "show" {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"(score (part :piano (measure (note c4 :q))))")
            .unwrap();
    }
    child.wait_with_output().unwrap()
}

#[test]
fn test_show_durations_writes_parseable_json() {
    let out = run(&["show", "durations", "--format", "json"], Stdio::piped());
    assert!(out.status.success());
    let categories: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(categories[0]["items"][0]["keyword"], ":w");
}

#[cfg(unix)]
#[test]
fn test_stdout_closed_consumer_exits_quietly() {
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    for args in [
        &["show", "durations"][..],
        &["show", "durations", "--format", "json"],
        &["compile"],
        &["check"],
    ] {
        let (reader, writer) = UnixStream::pair().unwrap();
        drop(reader);
        let out = run(args, Stdio::from(OwnedFd::from(writer)));
        assert!(out.status.success(), "{args:?} {out:?}");
        assert!(out.stderr.is_empty(), "{args:?} {out:?}");
    }
}

#[test]
fn test_compile_file_write_error_is_reported() {
    let out = run(&["compile", "-o", "."], Stdio::piped());
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Error writing output"));
}
