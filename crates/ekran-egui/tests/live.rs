//! Live updates through the headless harness: the streamed status panel
//! (examples/progress.jsonl) is applied line by line while it is shown.

use ekran_egui::headless::encode_png;
use ekran_egui::{parse_payload, Harness, HeadlessOptions};
use serde_json::{json, Value};

const MANIFEST: &str = env!("CARGO_MANIFEST_DIR");

/// The stream, one batch of messages per line.
fn stream() -> Vec<Vec<Value>> {
    let text =
        std::fs::read_to_string(format!("{MANIFEST}/../../examples/progress.jsonl")).unwrap();
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| parse_payload(l).unwrap())
        .collect()
}

/// A harness after the first three lines (surface, components, data).
fn started() -> (Harness, Vec<Vec<Value>>) {
    let mut lines = stream();
    let rest = lines.split_off(3);
    let first: Vec<Value> = lines.into_iter().flatten().collect();
    (
        Harness::new(&first, HeadlessOptions::default()).unwrap(),
        rest,
    )
}

fn compare(name: &str, png: &[u8]) {
    let path = format!("{MANIFEST}/../../snapshots/{name}.png");
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some_and(|v| v == "1") {
        std::fs::write(&path, png).unwrap();
        return;
    }
    let expected = std::fs::read(&path).expect("snapshot; run with UPDATE_SNAPSHOTS=1");
    let (ew, eh, epx) = ekran_egui::headless::decode_png(&expected).unwrap();
    let (aw, ah, apx) = ekran_egui::headless::decode_png(png).unwrap();
    let d = ekran_egui::headless::diff((ew, eh, &epx), (aw, ah, &apx), 16);
    assert!(
        d.ratio <= 0.002,
        "snapshot {name} differs: {:.3}%",
        d.ratio * 100.0
    );
}

#[test]
fn stream_round_trips() {
    let (mut harness, rest) = started();
    assert!(harness.frame(Vec::new()).1.is_none());
    assert_eq!(harness.value("/steps/0"), Some(json!("waiting")));
    for batch in &rest {
        harness.apply(batch).expect("update applies");
        let (drawn, outcome) = harness.frame(Vec::new());
        assert!(outcome.is_none());
        assert!(drawn.placeholders.is_empty(), "{:?}", drawn.placeholders);
    }
    assert_eq!(harness.value("/steps/3"), Some(json!("done ✓")));
    assert_eq!(harness.value("/status"), Some(json!("Deployed in 42 s")));
    compare("progress-done", &encode_png(&harness.screenshot()));
    // The last update replaced Cancel with a primary Close button.
    let outcome = harness.key(egui::Key::Enter).expect("Enter presses Close");
    assert_eq!(
        outcome.to_json(),
        json!({"surface": "deploy", "action": "done", "context": {"service": "billing-api"},
               "closed": false, "timeout": false})
    );
}

#[test]
fn cancel_mid_stream() {
    let (mut harness, rest) = started();
    for batch in &rest[..4] {
        harness.apply(batch).unwrap();
        harness.frame(Vec::new());
    }
    assert_eq!(harness.value("/steps/1"), Some(json!("running…")));
    compare("progress-running", &encode_png(&harness.screenshot()));
    let outcome = harness.click("cancel").expect("cancel");
    assert_eq!(outcome.action.as_deref(), Some("cancel_deploy"));
}

#[test]
fn bad_update_is_an_error_and_keeps_the_panel() {
    let (mut harness, _) = started();
    let bad = json!([{"version": "1.0", "updateDataModel": {"surfaceId": "nope", "value": {}}}]);
    assert!(harness.apply(bad.as_array().unwrap()).is_err());
    assert!(harness.frame(Vec::new()).0.placeholders.is_empty());
}
