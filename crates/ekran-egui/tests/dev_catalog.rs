//! Dev catalog (catalogs/dev/v1): Table, Code, Progress.

use ekran_core::{A2uiRs, Runtime};
use ekran_egui::headless::{decode_png, diff, encode_png};
use ekran_egui::{parse_payload, render_messages, Harness, HeadlessOptions, Theme};
use serde_json::{json, Value};

const MANIFEST: &str = env!("CARGO_MANIFEST_DIR");

fn load(path: &str) -> Vec<Value> {
    parse_payload(&std::fs::read_to_string(format!("{MANIFEST}/{path}")).unwrap()).unwrap()
}

fn fixture(name: &str) -> Vec<Value> {
    load(&format!("tests/fixtures/{name}.json"))
}

fn compare(name: &str, png: &[u8]) {
    let path = format!("{MANIFEST}/../../snapshots/{name}.png");
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some_and(|v| v == "1") {
        std::fs::write(&path, png).unwrap();
        return;
    }
    let expected = std::fs::read(&path).expect("snapshot; run with UPDATE_SNAPSHOTS=1");
    let (ew, eh, epx) = decode_png(&expected).unwrap();
    let (aw, ah, apx) = decode_png(png).unwrap();
    let d = diff((ew, eh, &epx), (aw, ah, &apx), 16);
    if d.ratio > 0.002 {
        std::fs::write(format!("{MANIFEST}/../../snapshots/{name}.new.png"), png).unwrap();
        panic!("snapshot {name} differs: {:.3}%", d.ratio * 100.0);
    }
}

fn check(name: &str, messages: &[Value], theme: Theme) {
    let options = HeadlessOptions {
        theme,
        ..Default::default()
    };
    let (canvas, out) = render_messages(messages, None, &options).expect("render");
    assert!(
        out.placeholders.is_empty(),
        "{name}: {:?}",
        out.placeholders
    );
    compare(name, &encode_png(&canvas));
}

#[test]
fn snapshots() {
    check("dev-table", &fixture("dev-table"), Theme::Light);
    check("dev-table-dark", &fixture("dev-table"), Theme::Dark);
    check("dev-code", &fixture("dev-code"), Theme::Light);
    check("dev-progress", &fixture("dev-progress"), Theme::Light);
    check(
        "example-test-results",
        &load("../../examples/test-results.json"),
        Theme::Light,
    );
}

#[test]
fn clicking_a_row_returns_that_rows_context() {
    let mut harness = Harness::new(&fixture("dev-table"), HeadlessOptions::default()).unwrap();
    let outcome = harness.click("table:3").expect("row 3 is clickable");
    assert_eq!(outcome.action.as_deref(), Some("open_test"));
    assert_eq!(
        outcome.context,
        json!({"name": "live_update_round_trip", "file": "tests/live.rs"})
    );
}

#[test]
fn basic_functions_work_on_dev_surfaces() {
    let mut runtime = A2uiRs::new().unwrap();
    runtime.apply_all(&fixture("dev-progress")).unwrap();
    let tree = runtime.tree("progress").unwrap();
    assert_eq!(
        tree.children[0].props["label"],
        json!("Building crates (5 of 12)")
    );
    assert_eq!(tree.children[0].props["value"], json!(5));
}

#[test]
fn unknown_props_are_rejected_on_dev_components() {
    let mut runtime = A2uiRs::new().unwrap();
    let mut messages = fixture("dev-code");
    messages[1]["updateComponents"]["components"][1]["code"] = json!(42);
    assert!(runtime.apply_all(&messages).is_err());
}

#[test]
fn table_rows_are_stacked_full_width_hit_areas() {
    let mut harness = Harness::new(&fixture("dev-table"), HeadlessOptions::default()).unwrap();
    let (drawn, _) = harness.frame(Vec::new());
    let rows: Vec<_> = drawn
        .hits
        .iter()
        .filter(|(a, _)| a.component_id.starts_with("table:"))
        .collect();
    assert_eq!(rows.len(), 4);
    for pair in rows.windows(2) {
        let (a, b) = (pair[0].1, pair[1].1);
        assert!((a.max.y - b.min.y).abs() < 0.5, "rows touch: {a:?} {b:?}");
        assert_eq!(a.width(), b.width());
    }
    assert_eq!(rows[3].0.scope, "/tests/3");
}

#[test]
fn bold_font_is_wider_than_regular() {
    let ctx = egui::Context::default();
    // Fonts load on the first pass; measure on the second.
    let mut widths = (0.0, 0.0);
    for _ in 0..2 {
        let mut output = ctx.run_ui(Default::default(), |ui| {
            let regular = egui::FontId::proportional(14.0);
            let bold = egui::FontId::new(14.0, egui::FontFamily::Name("ekran-bold".into()));
            if ui.fonts_mut(|f| f.families().contains(&bold.family)) {
                let w = |font: egui::FontId| {
                    ui.painter()
                        .layout_no_wrap("Test results".into(), font, egui::Color32::BLACK)
                        .size()
                        .x
                };
                widths = (w(regular), w(bold));
            }
        });
        output.textures_delta.clear();
        ekran_egui::install_fonts(&ctx);
    }
    assert!(widths.1 > widths.0 * 1.05, "{widths:?}");
}

#[test]
fn snapshots_part_b() {
    check("dev-diff", &fixture("dev-diff"), Theme::Light);
    check("dev-diff-dark", &fixture("dev-diff"), Theme::Dark);
    check("dev-log", &fixture("dev-log"), Theme::Light);
    check("dev-tree", &fixture("dev-tree"), Theme::Light);
    check("dev-chart", &fixture("dev-chart"), Theme::Light);
    check("dev-chart-dark", &fixture("dev-chart"), Theme::Dark);
    check(
        "example-code-review",
        &load("../../examples/code-review.json"),
        Theme::Light,
    );
}

fn hit_ids(harness: &mut Harness, prefix: &str) -> Vec<String> {
    let (drawn, _) = harness.frame(Vec::new());
    drawn
        .hits
        .iter()
        .map(|(a, _)| a.component_id.clone())
        .filter(|id| id.starts_with(prefix))
        .collect()
}

#[test]
fn tree_leaf_click_and_collapse() {
    let mut harness = Harness::new(&fixture("dev-tree"), HeadlessOptions::default()).unwrap();
    // ekran-egui starts collapsed: its leaf is not drawn.
    let ids = hit_ids(&mut harness, "root:");
    assert!(ids.contains(&"root:0/0/1".to_string()), "{ids:?}");
    assert!(!ids.contains(&"root:0/1/0".to_string()), "{ids:?}");
    let outcome = harness.click("root:0/0/1").expect("leaf click");
    assert_eq!(outcome.action.as_deref(), Some("open_file"));
    assert_eq!(
        outcome.context,
        json!({"path": "crates/ekran-core/src/assets.rs"})
    );
    // Collapse "crates": its descendants disappear; the top-level leaf stays.
    assert!(harness.click("root:toggle:0").is_none());
    for _ in 0..30 {
        harness.frame(Vec::new()); // let the collapse animation finish
    }
    let ids = hit_ids(&mut harness, "root:");
    assert!(!ids.iter().any(|id| id.starts_with("root:0/")), "{ids:?}");
    assert!(ids.contains(&"root:1".to_string()), "{ids:?}");
}

#[test]
fn chart_draws_its_series_colours() {
    let (canvas, _) =
        render_messages(&fixture("dev-chart"), None, &HeadlessOptions::default()).unwrap();
    let rgba = canvas.to_rgba8();
    let count = |c: [u8; 3]| {
        rgba.chunks(4)
            .filter(|p| (0..3).all(|i| p[i].abs_diff(c[i]) <= 6))
            .count()
    };
    let blue = count([59, 130, 246]);
    let orange = count([245, 158, 11]);
    assert!(blue > 2_000, "blue {blue} (line + bars)");
    assert!(orange > 300, "orange {orange} (second line)");
}
