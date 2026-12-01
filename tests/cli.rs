use std::io::Write;
use std::process::{Command, Output, Stdio};

fn invoke(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_atto-doctor"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch tool");
    if let Err(error) = child
        .stdin
        .take()
        .expect("pipe stdin")
        .write_all(input.as_bytes())
    {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().expect("collect output")
}

fn check(args: &[&str], input: &str, code: i32, expected: &str) {
    let result = invoke(args, input);
    let stderr = String::from_utf8(result.stderr).expect("UTF-8 diagnostics");
    assert_eq!(result.status.code(), Some(code), "{stderr}");
    if code == 2 {
        assert!(
            result.stdout.is_empty(),
            "invalid input published partial stdout"
        );
        assert!(
            stderr.contains(expected),
            "expected {expected:?} in {stderr:?}"
        );
    } else {
        assert!(stderr.is_empty(), "{stderr}");
        assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    }
}

#[test]
fn rejects_nonexistent_cli_path() {
    check(&["--cli", "not-a-cli-installation"], "", 2, "Atto CLI path");
}

#[test]
fn rejects_incomplete_override() {
    check(&["--cli"], "", 2, "usage");
}

#[test]
fn checks_jar_signature_before_reporting_java() {
    let filename = std::env::temp_dir().join(format!("atto-doctor-bad-{}.jar", std::process::id()));
    std::fs::write(&filename, b"not a ZIP file").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_atto-doctor"))
        .env("ORESLANG_COMPILER_JAR", &filename)
        .output()
        .unwrap();
    std::fs::remove_file(filename).unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("lacks a ZIP local file header"));
}
