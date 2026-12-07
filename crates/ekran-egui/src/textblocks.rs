//! Dev catalog text blocks: Diff and Log (monospace, one painted row per
//! line, clipped instead of wrapped).

use crate::draw::str_prop;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, Sense, Ui};
use ekran_core::Node;
use serde_json::Value;

/// One painted line: gutter texts (right-aligned columns), the text, an
/// optional background and text colour.
struct Line {
    gutter: Vec<String>,
    text: String,
    background: Option<Color32>,
    color: Color32,
}

/// Paints `lines` in a framed monospace block.
fn block(ui: &mut Ui, title: Option<&str>, lines: &[Line]) {
    let visuals = ui.visuals().clone();
    egui::Frame::new()
        .fill(visuals.faint_bg_color)
        .stroke(visuals.widgets.noninteractive.bg_stroke)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(title) = title.filter(|t| !t.is_empty()) {
                ui.label(
                    egui::RichText::new(title)
                        .family(crate::fonts::bold())
                        .size(13.0),
                );
            }
            let font: FontId = egui::TextStyle::Monospace.resolve(ui.style());
            let row_h = ui.fonts_mut(|f| f.row_height(&font));
            let glyph = ui.fonts_mut(|f| f.glyph_width(&font, '0'));
            let columns = lines.iter().map(|l| l.gutter.len()).max().unwrap_or(0);
            let widths: Vec<f32> = (0..columns)
                .map(|c| {
                    let chars = lines
                        .iter()
                        .filter_map(|l| l.gutter.get(c))
                        .map(|g| g.chars().count())
                        .max()
                        .unwrap_or(0);
                    glyph * chars as f32 + 10.0
                })
                .collect();
            let gutter: f32 = widths.iter().sum::<f32>() + if columns > 0 { 4.0 } else { 0.0 };
            let size = vec2(ui.available_width(), row_h * lines.len() as f32);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let painter = ui.painter_at(rect);
            for (i, line) in lines.iter().enumerate() {
                let y = rect.min.y + row_h * i as f32;
                if let Some(bg) = line.background {
                    painter.rect_filled(
                        Rect::from_min_size(pos2(rect.min.x, y), vec2(rect.width(), row_h)),
                        0.0,
                        bg,
                    );
                }
                let mut x = rect.min.x;
                for (c, text) in line.gutter.iter().enumerate() {
                    x += widths[c];
                    painter.text(
                        pos2(x - 10.0, y),
                        Align2::RIGHT_TOP,
                        text,
                        font.clone(),
                        visuals.weak_text_color(),
                    );
                }
                painter.text(
                    pos2(rect.min.x + gutter, y),
                    Align2::LEFT_TOP,
                    &line.text,
                    font.clone(),
                    line.color,
                );
            }
        });
}

/// `@@ -a,b +c,d @@` → (a, c).
fn hunk_start(line: &str) -> Option<(u64, u64)> {
    let mut parts = line.split_whitespace().skip(1);
    let number = |p: Option<&str>, sign: char| -> Option<u64> {
        p?.strip_prefix(sign)?.split(',').next()?.parse().ok()
    };
    Some((number(parts.next(), '-')?, number(parts.next(), '+')?))
}

pub(crate) fn diff(ui: &mut Ui, node: &Node) {
    let text = str_prop(node, "diff")
        .unwrap_or_default()
        .replace('\t', "    ");
    let visuals = ui.visuals().clone();
    let alpha = if visuals.dark_mode { 70 } else { 45 };
    let added = Color32::from_rgba_unmultiplied(46, 160, 67, alpha);
    let removed = Color32::from_rgba_unmultiplied(218, 54, 51, alpha);
    let (mut old, mut new) = (0u64, 0u64);
    let mut lines = Vec::new();
    for raw in text.lines() {
        let plain = |text: &str, color| Line {
            gutter: vec![String::new(), String::new()],
            text: text.to_owned(),
            background: None,
            color,
        };
        let line = if raw.starts_with("@@") {
            if let Some((a, c)) = hunk_start(raw) {
                (old, new) = (a, c);
            }
            plain(raw, visuals.weak_text_color())
        } else if [
            "diff ",
            "index ",
            "--- ",
            "+++ ",
            "new file",
            "deleted file",
        ]
        .iter()
        .any(|p| raw.starts_with(p))
        {
            plain(raw, visuals.strong_text_color())
        } else if let Some(rest) = raw.strip_prefix('+') {
            new += 1;
            Line {
                gutter: vec![String::new(), (new - 1).to_string()],
                text: format!("+{rest}"),
                background: Some(added),
                color: visuals.text_color(),
            }
        } else if let Some(rest) = raw.strip_prefix('-') {
            old += 1;
            Line {
                gutter: vec![(old - 1).to_string(), String::new()],
                text: format!("-{rest}"),
                background: Some(removed),
                color: visuals.text_color(),
            }
        } else if raw.starts_with('\\') {
            plain(raw, visuals.weak_text_color())
        } else {
            old += 1;
            new += 1;
            Line {
                gutter: vec![(old - 1).to_string(), (new - 1).to_string()],
                text: format!(" {}", raw.strip_prefix(' ').unwrap_or(raw)),
                background: None,
                color: visuals.text_color(),
            }
        };
        lines.push(line);
    }
    block(ui, str_prop(node, "title"), &lines);
}

pub(crate) fn log(ui: &mut Ui, node: &Node) {
    let visuals = ui.visuals().clone();
    let items: &[Value] = match node.props.get("lines") {
        Some(Value::Array(items)) => items,
        _ => &[],
    };
    let tail = node
        .props
        .get("tail")
        .and_then(Value::as_u64)
        .unwrap_or(200)
        .max(1) as usize;
    let skipped = items.len().saturating_sub(tail);
    let mut lines = Vec::new();
    if skipped > 0 {
        lines.push(Line {
            gutter: Vec::new(),
            text: format!("… {skipped} earlier lines"),
            background: None,
            color: visuals.weak_text_color(),
        });
    }
    for item in &items[skipped..] {
        let (text, level, time) = match item {
            Value::String(s) => (s.clone(), "", ""),
            Value::Object(o) => (
                o.get("text")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                o.get("level").and_then(Value::as_str).unwrap_or(""),
                o.get("time").and_then(Value::as_str).unwrap_or(""),
            ),
            other => (other.to_string(), "", ""),
        };
        let (badge, color) = match level {
            "error" => ("ERROR", visuals.error_fg_color),
            "warn" | "warning" => ("WARN", visuals.warn_fg_color),
            "info" => ("INFO", visuals.text_color()),
            "debug" => ("DEBUG", visuals.weak_text_color()),
            _ => ("", visuals.text_color()),
        };
        let mut prefix = String::new();
        if !time.is_empty() {
            prefix.push_str(time);
            prefix.push(' ');
        }
        if !badge.is_empty() {
            prefix.push_str(&format!("{badge:<5} "));
        }
        lines.push(Line {
            gutter: Vec::new(),
            text: format!("{prefix}{}", text.replace('\t', "    ")),
            background: None,
            color,
        });
    }
    block(ui, None, &lines);
}
