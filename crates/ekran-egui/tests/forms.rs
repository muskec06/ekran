//! Forms through the headless harness: typed and toggled values bind to the
//! data model, checks gate the submit button, and the action carries them.

use ekran_egui::{parse_payload, Harness, HeadlessOptions};
use serde_json::{json, Value};

fn load(path: &str) -> Vec<Value> {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    parse_payload(&std::fs::read_to_string(full).unwrap()).unwrap()
}

fn harness(path: &str) -> Harness {
    Harness::new(&load(path), HeadlessOptions::default()).unwrap()
}

#[test]
fn order_form_round_trips_its_values() {
    let mut h = harness("tests/fixtures/order-form.json");
    // Name is required: the primary button is disabled, Enter does nothing.
    assert!(h.click("submit").is_none());
    assert!(h.key(egui::Key::Enter).is_none());

    assert!(h.type_text("name", "Ada").is_none());
    assert_eq!(h.value("/order/name"), Some(json!("Ada")));
    assert!(h.click("size:l").is_none());
    assert!(h.click("extras:milk").is_none());
    assert!(h.click("extras:sugar").is_none());
    assert!(h.click("gift").is_none());
    assert_eq!(h.value("/order/gift"), Some(json!(true)));

    // Enter submits the default (primary) button.
    let outcome = h.key(egui::Key::Enter).expect("submitted");
    assert_eq!(outcome.action.as_deref(), Some("placeOrder"));
    assert_eq!(
        outcome.context,
        json!({
            "name": "Ada",
            "size": ["l"],
            "extras": ["milk", "sugar"],
            "cups": 1,
            "gift": true,
            "time": "08:30",
        })
    );
}

#[test]
fn login_form_round_trips_its_values() {
    let mut h = harness("../../vendor/a2ui/catalogs/basic/v1/examples/login-form.json");
    assert!(h.click("login_btn").is_none(), "disabled while invalid");

    h.type_text("email_field", "ada@example.com");
    h.type_text("password_field", "short");
    assert!(h.click("login_btn").is_none(), "password too short");

    h.type_text("password_field", "-and-long");
    assert_eq!(h.value("/password"), Some(json!("short-and-long")));
    let outcome = h.click("login_btn").expect("signed in");
    assert_eq!(outcome.action.as_deref(), Some("login"));
    assert_eq!(outcome.context, json!({"email": "ada@example.com"}));
}

#[test]
fn checkbox_toggles_back_and_forth() {
    let mut h = harness("tests/fixtures/checkbox.json");
    h.click("a");
    assert_eq!(h.value("/sub"), Some(json!(false)));
    h.click("a");
    assert_eq!(h.value("/sub"), Some(json!(true)));
}

#[test]
fn mutually_exclusive_choice_replaces_selection() {
    let mut h = harness("tests/fixtures/choicepicker.json");
    h.click("a:l");
    assert_eq!(h.value("/size"), Some(json!(["l"])));
    h.click("c:eu");
    assert_eq!(h.value("/region"), Some(json!(["eu"])));
}

#[test]
fn multiline_text_keeps_enter() {
    let mut h = harness("tests/fixtures/textfield.json");
    h.type_text("c", "line one");
    assert!(h.key(egui::Key::Enter).is_none());
    assert_eq!(h.value("/notes"), Some(json!("line one\n")));
}
