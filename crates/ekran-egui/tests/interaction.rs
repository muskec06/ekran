//! Interaction through the headless harness: clicking a button yields the
//! outcome the CLI prints and MCP returns.

use ekran_egui::{parse_payload, Harness, HeadlessOptions};
use serde_json::json;

fn approval() -> Vec<serde_json::Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/approval.json");
    parse_payload(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn clicking_approve_returns_action_json() {
    let mut harness = Harness::new(&approval(), HeadlessOptions::default()).unwrap();
    let outcome = harness.click("approve").expect("an outcome");
    assert_eq!(outcome.exit_code(), 0);
    assert_eq!(
        outcome.to_json(),
        json!({
            "surface": "approve-deploy",
            "action": "approve",
            "context": {"id": "deploy-142", "env": "production"},
            "closed": false,
            "timeout": false,
        })
    );
    let message = outcome.message.expect("A2UI action message");
    assert_eq!(message["version"], "1.0");
    assert_eq!(message["action"]["sourceComponentId"], "approve");
    assert!(message["action"]["timestamp"]
        .as_str()
        .unwrap()
        .ends_with('Z'));
}

#[test]
fn clicking_reject_returns_its_context() {
    let mut harness = Harness::new(&approval(), HeadlessOptions::default()).unwrap();
    let outcome = harness.click("reject").expect("an outcome");
    assert_eq!(outcome.action.as_deref(), Some("reject"));
    assert_eq!(outcome.context, json!({"id": "deploy-142"}));
}

#[test]
fn no_click_no_outcome() {
    let mut harness = Harness::new(&approval(), HeadlessOptions::default()).unwrap();
    assert!(harness.frame(Vec::new()).1.is_none());
    assert!(harness.click("missing").is_none());
}

#[test]
fn payload_shapes() {
    let one = r#"{"version":"1.0","deleteSurface":{"surfaceId":"x"}}"#;
    assert_eq!(parse_payload(one).unwrap().len(), 1);
    assert_eq!(parse_payload(&format!("[{one},{one}]")).unwrap().len(), 2);
    assert_eq!(
        parse_payload(&format!(r#"{{"messages":[{one}]}}"#))
            .unwrap()
            .len(),
        1
    );
    assert!(parse_payload("3").is_err());
    assert!(parse_payload("{").is_err());
}

fn fixture(name: &str) -> Vec<serde_json::Value> {
    let path = format!("{}/tests/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"));
    parse_payload(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn modal_trigger_opens_and_inner_button_acts() {
    let mut h = Harness::new(&fixture("modal-form"), HeadlessOptions::default()).unwrap();
    assert!(h.click("ship").is_none(), "content hidden until opened");
    assert!(h.click("open").is_none(), "trigger only opens the modal");
    let outcome = h.click("ship").expect("inner button acts");
    assert_eq!(outcome.action.as_deref(), Some("ship"));
    assert_eq!(outcome.context, json!({"release": "2.4"}));
}

#[test]
fn modal_close_button_and_escape_close_it() {
    let mut h = Harness::new(&fixture("modal-form"), HeadlessOptions::default()).unwrap();
    h.click("open");
    assert!(h.frame(Vec::new()).0.modal_open);
    h.click("dlg:close");
    assert!(!h.frame(Vec::new()).0.modal_open);
    h.click("open");
    h.key(egui::Key::Escape);
    assert!(!h.frame(Vec::new()).0.modal_open);
}

#[test]
fn tabs_expose_one_hit_per_tab() {
    let mut h = Harness::new(&fixture("tabs"), HeadlessOptions::default()).unwrap();
    h.frame(Vec::new());
    let (drawn, _) = h.frame(Vec::new());
    let tabs: Vec<String> = drawn
        .hits
        .into_iter()
        .map(|(a, _)| a.component_id)
        .filter(|id| id.starts_with("root:"))
        .collect();
    assert_eq!(tabs, ["root:0", "root:1", "root:2"]);
    assert!(drawn.placeholders.is_empty());
}
