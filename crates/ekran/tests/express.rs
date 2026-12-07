//! A2UI Express input (feature `express`): each example's `.express` file
//! renders the same pixels as its `.json` file, through the CLI and MCP.
#![cfg(feature = "express")]

use ekran_egui::headless::{decode_png, diff};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

const EXAMPLES: [&str; 4] = ["approve", "table", "test-results", "code-review"];

fn example(name: &str) -> String {
    format!("{}/../../examples/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn screenshot(args: &[&str], out: &std::path::Path) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_ekran"))
        .args(["show"])
        .args(args)
        .args(["--screenshot", out.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn express_examples_render_like_json() {
    let dir = std::env::temp_dir().join(format!("ekran-express-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in EXAMPLES {
        let a = dir.join(format!("{name}-json.png"));
        let b = dir.join(format!("{name}-express.png"));
        let from_json = screenshot(&[&example(&format!("{name}.json"))], &a);
        let from_express = screenshot(&[&example(&format!("{name}.express")), "--express"], &b);
        assert_eq!(from_json["placeholders"], json!([]));
        assert_eq!(from_json["surface"], from_express["surface"], "{name}");
        let (aw, ah, apx) = decode_png(&std::fs::read(&a).unwrap()).unwrap();
        let (bw, bh, bpx) = decode_png(&std::fs::read(&b).unwrap()).unwrap();
        let d = diff((aw, ah, &apx), (bw, bh, &bpx), 0);
        assert_eq!(d.differing, 0, "{name}: {aw}x{ah} vs {bw}x{bh}");
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn to_express_round_trips() {
    for name in EXAMPLES {
        let output = Command::new(env!("CARGO_BIN_EXE_ekran"))
            .args(["to-express", &example(&format!("{name}.json"))])
            .output()
            .unwrap();
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        // A Windows checkout may turn LF into CRLF.
        let committed = std::fs::read_to_string(example(&format!("{name}.express")))
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(
            value["express"].as_str().unwrap().trim_end(),
            committed.trim_end(),
            "{name}.express is stale: regenerate it with ekran to-express"
        );
    }
}

#[test]
fn mcp_screenshot_takes_express() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ekran"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let source = std::fs::read_to_string(example("approve.express")).unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        for request in [
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                   "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                              "clientInfo": {"name": "t", "version": "0"}}}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {
                "name": "screenshot", "arguments": {"messages": source, "format": "express"}}}),
            json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {
                "name": "screenshot", "arguments": {"messages": "root = Nope()", "format": "express"}}}),
        ] {
            writeln!(stdin, "{request}").unwrap();
        }
    }
    let responses: Vec<Value> = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map(|l| serde_json::from_str(&l.unwrap()).unwrap())
        .collect();
    child.wait().unwrap();
    let by_id = |id: i64| responses.iter().find(|r| r["id"] == id).unwrap();
    let ok = &by_id(2)["result"];
    assert_eq!(ok["isError"], false, "{ok}");
    assert_eq!(ok["structuredContent"]["surface"], "approve-migration");
    let bad = &by_id(3)["result"];
    assert_eq!(bad["isError"], true);
    assert!(bad["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("express"));
}
