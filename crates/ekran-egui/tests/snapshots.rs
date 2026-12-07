//! Snapshot tests: render a payload headless and compare it with
//! `snapshots/<name>.png`. `UPDATE_SNAPSHOTS=1 cargo test` rewrites them.

use ekran_egui::headless::{decode_png, diff, encode_png};
use ekran_egui::{render_messages, Harness, HeadlessOptions, Theme};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// A pixel differs when a channel differs by more than this.
const CHANNEL_THRESHOLD: u8 = 16;
/// At most this share of pixels may differ.
const MAX_RATIO: f64 = 0.002;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture(name: &str) -> Vec<Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn example(name: &str) -> Vec<Value> {
    let path = root().join(format!(
        "vendor/a2ui/catalogs/basic/v1/examples/{name}.json"
    ));
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    doc["messages"].as_array().unwrap().clone()
}

fn project_example(name: &str) -> Vec<Value> {
    let path = root().join(format!("examples/{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn check(name: &str, messages: &[Value], theme: Theme) {
    let options = HeadlessOptions {
        theme,
        ..Default::default()
    };
    let (canvas, _) = render_messages(messages, None, &options).expect("render");
    compare(name, &encode_png(&canvas));
}

/// Compares `png` with `snapshots/<name>.png` (or rewrites it).
fn compare(name: &str, png: &[u8]) {
    let png = png.to_vec();
    let path = root().join(format!("snapshots/{name}.png"));
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some_and(|v| v == "1") {
        std::fs::write(&path, &png).unwrap();
        return;
    }
    let Ok(expected) = std::fs::read(&path) else {
        panic!(
            "missing snapshot {}; run with UPDATE_SNAPSHOTS=1",
            path.display()
        );
    };
    let (ew, eh, epx) = decode_png(&expected).unwrap();
    let (aw, ah, apx) = decode_png(&png).unwrap();
    let d = diff((ew, eh, &epx), (aw, ah, &apx), CHANNEL_THRESHOLD);
    if d.ratio > MAX_RATIO {
        let new = root().join(format!("snapshots/{name}.new.png"));
        std::fs::write(&new, &png).unwrap();
        panic!(
            "snapshot {name} differs: {} px ({:.3}%), {ew}x{eh} vs {aw}x{ah}; actual in {}",
            d.differing,
            d.ratio * 100.0,
            new.display()
        );
    }
}

macro_rules! snapshot {
    ($test:ident, $name:literal, $messages:expr, $theme:expr) => {
        #[test]
        fn $test() {
            check($name, &$messages, $theme);
        }
    };
}

snapshot!(text, "text", fixture("text"), Theme::Light);
snapshot!(layout, "layout", fixture("layout"), Theme::Light);
snapshot!(list, "list", fixture("list"), Theme::Light);
snapshot!(card, "card", fixture("card"), Theme::Light);
snapshot!(button, "button", fixture("button"), Theme::Light);
snapshot!(divider, "divider", fixture("divider"), Theme::Light);
snapshot!(icon, "icon", fixture("icon"), Theme::Light);
snapshot!(
    placeholder,
    "placeholder",
    fixture("placeholder"),
    Theme::Light
);
snapshot!(media, "media", fixture("media"), Theme::Light);
snapshot!(media_dark, "media-dark", fixture("media"), Theme::Dark);
snapshot!(approval, "approval", fixture("approval"), Theme::Light);
snapshot!(textfield, "textfield", fixture("textfield"), Theme::Light);
snapshot!(checkbox, "checkbox", fixture("checkbox"), Theme::Light);
snapshot!(
    choicepicker,
    "choicepicker",
    fixture("choicepicker"),
    Theme::Light
);
snapshot!(slider, "slider", fixture("slider"), Theme::Light);
snapshot!(datetime, "datetime", fixture("datetime"), Theme::Light);
snapshot!(
    order_form,
    "order-form",
    fixture("order-form"),
    Theme::Light
);
snapshot!(
    order_form_dark,
    "order-form-dark",
    fixture("order-form"),
    Theme::Dark
);
snapshot!(tabs, "tabs", fixture("tabs"), Theme::Light);
snapshot!(
    modal_closed,
    "modal-closed",
    fixture("modal-form"),
    Theme::Light
);
snapshot!(
    gate_table,
    "gate-table",
    project_example("table"),
    Theme::Light
);
snapshot!(
    gate_approve,
    "gate-approve",
    project_example("approve"),
    Theme::Light
);
snapshot!(card_dark, "card-dark", fixture("card"), Theme::Dark);
snapshot!(button_dark, "button-dark", fixture("button"), Theme::Dark);
snapshot!(
    contact_card,
    "example-contact-card",
    example("contact-card"),
    Theme::Light
);
snapshot!(
    flight_status,
    "example-flight-status",
    example("flight-status"),
    Theme::Dark
);

#[test]
fn tabs_second_tab() {
    let mut h = Harness::new(&fixture("tabs"), HeadlessOptions::default()).unwrap();
    h.click("root:1");
    compare("tabs-second", &encode_png(&h.screenshot()));
}

#[test]
fn modal_open() {
    let mut h = Harness::new(&fixture("modal-form"), HeadlessOptions::default())
        .unwrap()
        .with_screen_height(320.0);
    assert!(h.click("open").is_none());
    compare("modal-open", &encode_png(&h.screenshot()));
}

#[test]
fn placeholders_are_reported() {
    let (_, out) = render_messages(&fixture("placeholder"), None, &HeadlessOptions::default())
        .expect("render");
    // Only the component that has not arrived; the network Image is drawn
    // as a blocked box, not a placeholder.
    assert_eq!(out.placeholders, vec![String::new()]);
    assert_eq!(out.asset_errors.len(), 1);
    assert!(out.asset_errors[0].1.contains("network access is off"));
}

/// Asset policy, headless: data URIs load, network and files are blocked
/// by default.
#[test]
fn media_asset_policy() {
    let (_, out) =
        render_messages(&fixture("media"), None, &HeadlessOptions::default()).expect("render");
    assert!(out.placeholders.is_empty());
    let urls: Vec<&str> = out.asset_errors.iter().map(|(u, _)| u.as_str()).collect();
    assert_eq!(urls, ["https://example.com/logo.png", "/etc/hostname"]);
    assert!(out.asset_errors[0].1.starts_with("blocked: network"));
    assert!(out.asset_errors[1]
        .1
        .starts_with("blocked: local files are off"));
}

/// Every vendored basic example renders; prints how many need no placeholder.
#[test]
fn gallery() {
    let dir = root().join("vendor/a2ui/catalogs/basic/v1/examples");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".json").map(str::to_owned))
        .collect();
    names.sort();
    let mut clean = 0;
    for name in &names {
        let (_, out) = render_messages(&example(name), None, &HeadlessOptions::default())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        if out.placeholders.is_empty() {
            clean += 1;
        } else {
            let mut kinds = out.placeholders.clone();
            kinds.sort();
            kinds.dedup();
            eprintln!("placeholders {name}: {kinds:?}");
        }
    }
    eprintln!(
        "gallery: {clean}/{} render with zero placeholders",
        names.len()
    );
}

/// The decoded image reaches the pixels: the fixture's PNG is half blue
/// (40, 90, 200), half orange (240, 140, 30).
#[test]
fn media_pixels_come_from_the_image() {
    let (canvas, _) =
        render_messages(&fixture("media"), None, &HeadlessOptions::default()).expect("render");
    let near = |p: &[u8], c: [u8; 3]| (0..3).all(|i| p[i].abs_diff(c[i]) <= 8);
    let rgba = canvas.to_rgba8();
    let count = |c: [u8; 3]| rgba.chunks(4).filter(|p| near(p, c)).count();
    // 4 fit boxes of 120x90, half of each roughly per colour, plus poster.
    assert!(
        count([40, 90, 200]) > 10_000,
        "blue {}",
        count([40, 90, 200])
    );
    assert!(
        count([240, 140, 30]) > 10_000,
        "orange {}",
        count([240, 140, 30])
    );
}
