//! CLI contract: stdout is one JSON line, logs on stderr, exit codes.

use serde_json::Value;
use std::process::{Command, Output};

fn ekran(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ekran"))
        .args(args)
        .output()
        .expect("run ekran")
}

fn stdout_json(out: &Output) -> Value {
    let text = String::from_utf8(out.stdout.clone()).unwrap();
    assert_eq!(text.lines().count(), 1, "one JSON line: {text:?}");
    serde_json::from_str(&text).unwrap()
}

fn fixture(name: &str) -> String {
    format!(
        "{}/../ekran-egui/tests/fixtures/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    )
}

#[test]
fn screenshot_writes_png_and_json() {
    let dir = std::env::temp_dir().join(format!("ekran-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("approval.png");
    let out = ekran(&[
        "show",
        &fixture("approval"),
        "--screenshot",
        png.to_str().unwrap(),
        "--size",
        "400x300",
        "--theme",
        "dark",
    ]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json = stdout_json(&out);
    assert_eq!(json["surface"], "approve-deploy");
    assert_eq!(json["width"], 800);
    assert_eq!(json["placeholders"], serde_json::json!([]));
    let bytes = std::fs::read(&png).unwrap();
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn missing_file_is_error_1() {
    let out = ekran(&["show", "/definitely/not/here.json", "--screenshot", "x.png"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout_json(&out)["error"]["code"], "IO_ERROR");
    assert!(!out.stderr.is_empty());
}

#[test]
fn invalid_payload_is_error_1() {
    let dir = std::env::temp_dir().join(format!("ekran-cli-bad-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bad = dir.join("bad.json");
    std::fs::write(
        &bad,
        r#"[{"version":"1.0","updateComponents":{"surfaceId":"nope","components":[]}}]"#,
    )
    .unwrap();
    let out = ekran(&["show", bad.to_str().unwrap(), "--screenshot", "x.png"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout_json(&out)["error"]["code"], "PAYLOAD_ERROR");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn usage_errors() {
    assert_eq!(ekran(&[]).status.code(), Some(1));
    assert_eq!(ekran(&["show"]).status.code(), Some(1));
    assert_eq!(
        ekran(&["show", "a.json", "--size", "big"]).status.code(),
        Some(1)
    );
    assert_eq!(ekran(&["show", "a.json", "--bogus"]).status.code(), Some(1));
}

#[test]
fn version_prints_version() {
    let out = ekran(&["--version"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8(out.stdout).unwrap().starts_with("ekran "));
}
