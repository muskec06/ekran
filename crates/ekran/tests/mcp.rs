//! Scripted MCP client: initialize, list tools, call `screenshot` end to end.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

/// Sends `requests` to `ekran mcp`, closes stdin, returns responses by id.
fn session(requests: &[Value]) -> HashMap<i64, Value> {
    session_with(requests, &[])
}

fn session_with(requests: &[Value], remove_env: &[&str]) -> HashMap<i64, Value> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ekran"));
    remove_env.iter().for_each(|v| {
        command.env_remove(v);
    });
    let mut child = command
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn ekran mcp");
    {
        let mut stdin = child.stdin.take().unwrap();
        for request in requests {
            writeln!(stdin, "{request}").unwrap();
        }
    }
    let mut responses = HashMap::new();
    for line in BufReader::new(child.stdout.take().unwrap()).lines() {
        let value: Value = serde_json::from_str(&line.unwrap()).expect("JSON line");
        assert_eq!(value["jsonrpc"], "2.0");
        responses.insert(value["id"].as_i64().unwrap_or(-1), value);
    }
    assert!(child.wait().unwrap().success());
    responses
}

fn approval() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ekran-egui/tests/fixtures/approval.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn init() -> Vec<Value> {
    vec![
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "test", "version": "0"}}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    ]
}

fn call(id: i64, name: &str, arguments: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
           "params": {"name": name, "arguments": arguments}})
}

#[test]
fn list_tools_and_screenshot_round_trip() {
    let mut requests = init();
    requests.push(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
    requests.push(call(
        3,
        "screenshot",
        json!({"messages": approval(), "theme": "dark"}),
    ));
    requests.push(json!({"jsonrpc": "2.0", "id": 4, "method": "ping"}));
    let r = session(&requests);

    assert_eq!(r[&1]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(r[&1]["result"]["serverInfo"]["name"], "ekran");

    let names: Vec<&str> = r[&2]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["show", "open", "update", "wait", "screenshot", "close"]
    );

    let shot = &r[&3]["result"];
    assert_eq!(shot["isError"], false, "{shot}");
    assert_eq!(shot["structuredContent"]["surface"], "approve-deploy");
    assert_eq!(shot["structuredContent"]["width"], 960);
    let image = &shot["content"][1];
    assert_eq!(image["type"], "image");
    assert_eq!(image["mimeType"], "image/png");
    assert!(image["data"].as_str().unwrap().starts_with("iVBORw0KGgo"));

    assert_eq!(r[&4]["result"], json!({}));
}

#[test]
fn bad_payload_is_tool_error_naming_the_field() {
    let mut requests = init();
    let bad = json!([
        {"version": "1.0", "createSurface": {"surfaceId": "s",
            "catalogId": "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json"}},
        {"version": "1.0", "updateComponents": {"surfaceId": "s", "components": [
            {"id": "root", "component": "Icon", "name": "notAnIcon"}]}}
    ]);
    requests.push(call(2, "screenshot", json!({"messages": bad})));
    requests.push(call(3, "screenshot", json!({})));
    requests.push(call(4, "nope", json!({})));
    requests.push(call(5, "close", json!({})));
    let r = session(&requests);

    let err = &r[&2]["result"];
    assert_eq!(err["isError"], true);
    let text = err["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("messages[1]") && text.contains("/name"),
        "{text}"
    );

    assert_eq!(r[&3]["result"]["isError"], true);
    assert_eq!(r[&4]["error"]["code"], -32602);
    assert_eq!(r[&5]["result"]["content"][0]["text"], "{\"closed\":false}");
}

#[test]
fn parse_error_and_unknown_method() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ekran"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        writeln!(stdin, "not json").unwrap();
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":9,"method":"resources/list"}}"#
        )
        .unwrap();
    }
    let lines: Vec<Value> = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map(|l| serde_json::from_str(&l.unwrap()).unwrap())
        .collect();
    child.wait().unwrap();
    assert!(lines.iter().any(|v| v["error"]["code"] == -32700));
    assert!(lines
        .iter()
        .any(|v| v["id"] == 9 && v["error"]["code"] == -32601));
}

#[test]
fn update_and_wait_need_an_open_window() {
    let mut requests = init();
    requests.push(call(2, "update", json!({"messages": approval()})));
    requests.push(call(3, "wait", json!({"timeout": 1})));
    requests.push(call(4, "close", json!({})));
    let r = session(&requests);
    for id in [2, 3] {
        let result = &r[&id]["result"];
        assert_eq!(result["isError"], true, "{result}");
        assert!(result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("call `open` first"));
    }
    assert_eq!(r[&4]["result"]["structuredContent"]["closed"], false);
}

/// An invalid payload is reported before any window opens.
#[test]
fn open_with_bad_payload_is_tool_error() {
    let mut requests = init();
    requests.push(call(2, "open", json!({"messages": [{"version": "1.0"}]})));
    let r = session(&requests);
    assert_eq!(r[&2]["result"]["isError"], true, "{}", r[&2]);
}

/// Without a display, `show` and `open` say so and point to `screenshot`.
#[cfg(target_os = "linux")]
#[test]
fn show_and_open_without_display_are_clear_errors() {
    // One call per server: calls sent together would find the slot busy.
    for tool in ["show", "open"] {
        let mut requests = init();
        requests.push(call(2, tool, json!({"messages": approval()})));
        let r = session_with(&requests, &["DISPLAY", "WAYLAND_DISPLAY"]);
        let result = &r[&2]["result"];
        assert_eq!(result["isError"], true, "{result}");
        let text = result["content"][0]["text"].as_str().unwrap();
        assert!(
            text.starts_with("no display") && text.contains("screenshot"),
            "{text}"
        );
    }
}

/// A payload with one component; `version` and the component are what the
/// agent-guidance tests vary.
fn one_component(version: Value, component: Value) -> Value {
    let basic = "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";
    json!([
        {"version": version, "createSurface": {"surfaceId": "s", "catalogId": basic}},
        {"version": "1.0", "updateDataModel": {"surfaceId": "s", "value": {"x": "hi"}}},
        {"version": "1.0", "updateComponents": {"surfaceId": "s", "components": [component]}}
    ])
}

/// The four mistakes an agent made in the Phase 1 user check each get a hint
/// (results/2026-12-07-gate-phase1-user.json); `${/x}` gets a warning.
#[test]
fn payload_mistakes_get_hints() {
    let text = json!({"id": "root", "component": "Text", "text": "T"});
    let cases = [
        (
            one_component(json!("v1.0"), text.clone()),
            r#""version": "1.0""#,
        ),
        (
            one_component(
                json!("1.0"),
                json!({"id": "root", "component": "Text", "text": {"path": "/x"}}),
            ),
            r#"{"@path": "/field"}"#,
        ),
        (
            one_component(
                json!("1.0"),
                json!({"id": "root", "component": "Progress", "value": 0.5}),
            ),
            "catalogs/dev/v1/catalog.json",
        ),
        (
            one_component(
                json!("1.0"),
                json!({"id": "root", "component": "Text", "variant": "h3", "text": "T"}),
            ),
            "## Title",
        ),
    ];
    let mut requests = init();
    for (i, (messages, _)) in cases.iter().enumerate() {
        requests.push(call(
            10 + i as i64,
            "screenshot",
            json!({"messages": messages}),
        ));
    }
    requests.push(call(
        20,
        "screenshot",
        json!({"messages": one_component(json!("1.0"), json!({"id": "root", "component": "Text", "text": "${/x}"}))}),
    ));
    let r = session(&requests);
    for (i, (_, hint)) in cases.iter().enumerate() {
        let result = &r[&(10 + i as i64)]["result"];
        assert_eq!(result["isError"], true, "{result}");
        let text = result["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("\nhint: ") && text.contains(hint), "{text}");
    }
    let warned = &r[&20]["result"];
    assert_eq!(warned["isError"], false, "{warned}");
    let summary: Value =
        serde_json::from_str(warned["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(
        summary["warnings"][0]
            .as_str()
            .unwrap()
            .contains(r#"{"@path": "/x"}"#),
        "{summary}"
    );
}

/// The payload rules reach the agent once, in the server instructions.
#[test]
fn instructions_state_the_payload_rules() {
    let r = session(&init());
    let text = r[&1]["result"]["instructions"].as_str().unwrap();
    for rule in [
        r#""version": "1.0""#,
        r#"{"@path": "/field"}"#,
        "## Title",
        "catalogs/dev/v1/catalog.json",
    ] {
        assert!(text.contains(rule), "missing {rule}");
    }
}
