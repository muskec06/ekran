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

/// A payload naming a local image: blocked by default, loaded with
/// `--allow-dir`, blocked again when it escapes that directory.
#[test]
fn allow_dir_controls_local_images() {
    let dir = std::env::temp_dir().join(format!("ekran-cli-assets-{}", std::process::id()));
    let allowed = dir.join("allowed");
    std::fs::create_dir_all(&allowed).unwrap();
    // Reuse the media fixture's PNG (a data URI) as a file on disk.
    let media: Value =
        serde_json::from_str(&std::fs::read_to_string(fixture("media")).unwrap()).unwrap();
    let uri = media[1]["updateComponents"]["components"][2]["url"]
        .as_str()
        .unwrap()
        .to_owned();
    let png = ekran_core::base64::decode(uri.split_once(',').unwrap().1).unwrap();
    std::fs::write(allowed.join("logo.png"), &png).unwrap();
    std::fs::write(dir.join("outside.png"), &png).unwrap();
    let payload = |url: &str| {
        serde_json::json!([
            {"version": "1.0", "createSurface": {"surfaceId": "s",
              "catalogId": "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json"}},
            {"version": "1.0", "updateComponents": {"surfaceId": "s", "components": [
              {"id": "root", "component": "Image", "url": url}]}}
        ])
        .to_string()
    };
    let input = dir.join("in.json");
    let shot = dir.join("out.png");
    let run = |url: &str, allow: bool| {
        std::fs::write(&input, payload(url)).unwrap();
        let mut args = vec![
            "show",
            input.to_str().unwrap(),
            "--screenshot",
            shot.to_str().unwrap(),
        ];
        if allow {
            args.extend(["--allow-dir", allowed.to_str().unwrap()]);
        }
        let out = ekran(&args);
        assert_eq!(out.status.code(), Some(0));
        stdout_json(&out)
    };
    let logo = allowed.join("logo.png");
    let logo = logo.to_str().unwrap();
    let blocked = run(logo, false);
    assert!(blocked["asset_errors"][0]["error"]
        .as_str()
        .unwrap()
        .contains("--allow-dir"));
    assert!(run(logo, true).get("asset_errors").is_none());
    assert!(run("logo.png", true).get("asset_errors").is_none());
    let escaped = run("../outside.png", true);
    assert!(escaped["asset_errors"][0]["error"]
        .as_str()
        .unwrap()
        .contains("outside the allowed directories"));
    let bad = ekran(&["mcp", "--allow-dir", "/definitely/not/here"]);
    assert_eq!(bad.status.code(), Some(1));
    std::fs::remove_dir_all(&dir).ok();
}

#[cfg(not(feature = "express"))]
#[test]
fn express_needs_the_feature() {
    let out = ekran(&[
        "show",
        &fixture("approval"),
        "--express",
        "--screenshot",
        "x.png",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout_json(&out)["error"]["message"]
        .as_str()
        .unwrap()
        .contains("express"));
}

/// `ekran show` with no display asks in the terminal. `setsid` drops the
/// controlling terminal, so the answers come from stdin and the prompts go
/// to stderr; stdout keeps the one JSON line.
#[cfg(target_os = "linux")]
#[test]
fn no_display_falls_back_to_the_terminal() {
    use std::io::Write;
    let run = |extra: &[&str], answers: &str| {
        let mut child = Command::new("setsid")
            .arg(env!("CARGO_BIN_EXE_ekran"))
            .arg("show")
            .arg(fixture("approval"))
            .args(extra)
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("run setsid ekran");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(answers.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    };
    let out = run(&[], "\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("Choose"), "{stderr}");
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    assert!(stdout_json(&out)["action"].is_string());
    let out = run(&["--terminal"], "q\n");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(stdout_json(&out)["closed"], true);
}

#[test]
fn terminal_flag_conflicts() {
    let out = ekran(&["show", "-", "--follow", "--terminal"]);
    assert_eq!(out.status.code(), Some(1));
    let out = ekran(&[
        "show",
        &fixture("approval"),
        "--terminal",
        "--screenshot",
        "x.png",
    ]);
    assert_eq!(out.status.code(), Some(1));
}

/// CLI errors carry the same hint as MCP, in the JSON and on stderr.
#[test]
fn payload_error_has_a_hint() {
    let dir = std::env::temp_dir().join(format!("ekran-hint-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("v.json");
    std::fs::write(
        &file,
        r#"[{"version":"v1.0","createSurface":{"surfaceId":"s","catalogId":"https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json"}}]"#,
    )
    .unwrap();
    let out = ekran(&["show", file.to_str().unwrap(), "--screenshot", "x.png"]);
    assert_eq!(out.status.code(), Some(1));
    let error = &stdout_json(&out)["error"];
    assert!(
        error["hint"]
            .as_str()
            .unwrap()
            .contains(r#""version": "1.0""#),
        "{error}"
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("ekran: hint:"));
}
