//! Dev catalog components (catalogs/dev/v1): Table, Code, Progress.

use crate::draw::{str_prop, Activation, DrawOutput};
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Galley, Rect, Sense, Stroke, StrokeKind, Ui,
};
use ekran_core::Node;
use serde_json::Value;
use std::sync::Arc;

const CELL_PAD_X: f32 = 8.0;
const CELL_PAD_Y: f32 = 5.0;

/// A cell value as text: strings as they are, other JSON compactly.
fn cell_text(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

struct Column {
    key: String,
    header: String,
    align: Align2,
}

fn columns(node: &Node) -> Vec<Column> {
    let Some(Value::Array(columns)) = node.props.get("columns") else {
        return Vec::new();
    };
    columns
        .iter()
        .filter_map(|c| {
            let key = c.get("key")?.as_str()?.to_owned();
            Some(Column {
                header: c
                    .get("header")
                    .and_then(Value::as_str)
                    .unwrap_or(&key)
                    .to_owned(),
                align: match c.get("align").and_then(Value::as_str) {
                    Some("end") => Align2::RIGHT_CENTER,
                    Some("center") => Align2::CENTER_CENTER,
                    _ => Align2::LEFT_CENTER,
                },
                key,
            })
        })
        .collect()
}

pub(crate) fn table(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    let columns = columns(node);
    let rows: &[Value] = match node.props.get("rows") {
        Some(Value::Array(rows)) => rows,
        _ => &[],
    };
    if columns.is_empty() {
        return;
    }
    let visuals = ui.visuals().clone();
    let body = egui::TextStyle::Body.resolve(ui.style());
    let bold = FontId::new(body.size, crate::fonts::bold());
    let layout = |text: String, font: &FontId, color: Color32| -> Arc<Galley> {
        ui.painter().layout_no_wrap(text, font.clone(), color)
    };
    let header: Vec<Arc<Galley>> = columns
        .iter()
        .map(|c| layout(c.header.clone(), &bold, visuals.strong_text_color()))
        .collect();
    let cells: Vec<Vec<Arc<Galley>>> = rows
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|c| layout(cell_text(row.get(&c.key)), &body, visuals.text_color()))
                .collect()
        })
        .collect();
    let mut widths: Vec<f32> = (0..columns.len())
        .map(|i| {
            let widest = cells
                .iter()
                .map(|r| r[i].size().x)
                .fold(header[i].size().x, f32::max);
            widest + 2.0 * CELL_PAD_X
        })
        .collect();
    let natural: f32 = widths.iter().sum();
    let available = ui.available_width();
    if natural > available {
        // Too wide: shrink every column; cell text is clipped.
        widths.iter_mut().for_each(|w| *w *= available / natural);
    }
    let width: f32 = widths.iter().sum();
    let row_h = ui.fonts_mut(|f| f.row_height(&body)) + 2.0 * CELL_PAD_Y;
    let height = row_h * (rows.len() + 1) as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter_at(rect.expand(1.0));
    let radius = CornerRadius::same(4);
    let line = visuals.widgets.noninteractive.bg_stroke;
    let header_rect = Rect::from_min_size(rect.min, vec2(width, row_h));
    painter.rect_filled(
        header_rect,
        CornerRadius {
            nw: 4,
            ne: 4,
            sw: 0,
            se: 0,
        },
        visuals.faint_bg_color,
    );
    let action = node
        .props
        .get("action")
        .is_some_and(|a| a.get("event").is_some());
    let base = node.bindings.get("rows");
    for (r, row_cells) in std::iter::once(&header).chain(cells.iter()).enumerate() {
        let top = rect.min.y + row_h * r as f32;
        let row_rect = Rect::from_min_size(pos2(rect.min.x, top), vec2(width, row_h));
        if r > 0 {
            painter.hline(rect.x_range(), top, line);
            if action {
                let index = r - 1;
                let scope = base.map_or_else(|| node.scope.clone(), |b| format!("{b}/{index}"));
                let response = ui
                    .interact(row_rect, ui.scope_id().with(("row", index)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if response.hovered() {
                    painter.rect_filled(row_rect, 0.0, visuals.widgets.hovered.weak_bg_fill);
                }
                let activation = Activation {
                    component_id: node.id.clone(),
                    scope,
                };
                out.hits.push((
                    Activation {
                        component_id: format!("{}:{index}", node.id),
                        scope: activation.scope.clone(),
                    },
                    row_rect,
                ));
                if response.clicked() {
                    out.activations.push(activation);
                }
            }
        }
        let mut x = rect.min.x;
        for (c, galley) in row_cells.iter().enumerate() {
            let cell = Rect::from_min_size(pos2(x, top), vec2(widths[c], row_h));
            let inner = cell.shrink2(vec2(CELL_PAD_X, 0.0));
            let anchor = columns[c].align.pos_in_rect(&inner);
            let at = columns[c].align.anchor_size(anchor, galley.size()).min;
            ui.painter_at(inner.expand2(vec2(0.0, CELL_PAD_Y))).galley(
                at,
                galley.clone(),
                visuals.text_color(),
            );
            x += widths[c];
        }
    }
    painter.rect_stroke(rect, radius, line, StrokeKind::Inside);
}

pub(crate) fn code(ui: &mut Ui, node: &Node) {
    let text = str_prop(node, "code")
        .unwrap_or_default()
        .replace('\t', "    ");
    let numbers = node
        .props
        .get("lineNumbers")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let start = node
        .props
        .get("startLine")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .max(1);
    let visuals = ui.visuals().clone();
    let lines: Vec<&str> = text.trim_end_matches('\n').split('\n').collect();
    egui::Frame::new()
        .fill(visuals.faint_bg_color)
        .stroke(visuals.widgets.noninteractive.bg_stroke)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(language) = str_prop(node, "language").filter(|l| !l.is_empty()) {
                ui.label(egui::RichText::new(language).small().weak());
            }
            let font = egui::TextStyle::Monospace.resolve(ui.style());
            let row_h = ui.fonts_mut(|f| f.row_height(&font));
            let last = start + lines.len() as u64 - 1;
            let gutter = if numbers {
                let digits = last.to_string().len();
                ui.fonts_mut(|f| f.glyph_width(&font, '0')) * digits as f32 + 12.0
            } else {
                0.0
            };
            let size = vec2(ui.available_width(), row_h * lines.len() as f32);
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let painter = ui.painter_at(rect);
            for (i, line) in lines.iter().enumerate() {
                let y = rect.min.y + row_h * i as f32;
                if numbers {
                    painter.text(
                        pos2(rect.min.x + gutter - 12.0, y),
                        Align2::RIGHT_TOP,
                        (start + i as u64).to_string(),
                        font.clone(),
                        visuals.weak_text_color(),
                    );
                }
                painter.text(
                    pos2(rect.min.x + gutter, y),
                    Align2::LEFT_TOP,
                    *line,
                    font.clone(),
                    visuals.text_color(),
                );
            }
        });
}

pub(crate) fn progress(ui: &mut Ui, node: &Node) {
    let max = node
        .props
        .get("max")
        .and_then(Value::as_f64)
        .filter(|m| *m > 0.0)
        .unwrap_or(1.0);
    let fraction = node
        .props
        .get("value")
        .and_then(Value::as_f64)
        .map(|v| (v / max).clamp(0.0, 1.0) as f32);
    let label = str_prop(node, "label").unwrap_or_default();
    let visuals = ui.visuals().clone();
    if !label.is_empty() || fraction.is_some() {
        ui.horizontal(|ui| {
            ui.label(label);
            if let Some(f) = fraction {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(format!("{:.0} %", f * 100.0)).weak());
                });
            }
        });
    }
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
    let radius = CornerRadius::same(4);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, radius, visuals.extreme_bg_color);
    let fill = visuals.selection.bg_fill;
    match fraction {
        Some(f) => {
            let done = Rect::from_min_size(rect.min, vec2(rect.width() * f, rect.height()));
            painter.rect_filled(done, radius, fill);
        }
        None => {
            // A segment sweeping across; deterministic at time 0 (headless).
            let t = ui.input(|i| i.time);
            let phase = ((t * 0.7 + 0.3).fract()) as f32;
            let x = rect.min.x + rect.width() * (phase * 1.3 - 0.3);
            let segment = Rect::from_min_size(pos2(x, rect.min.y), vec2(rect.width() * 0.3, 8.0));
            painter.rect_filled(segment, radius, fill);
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(16));
        }
    }
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, visuals.widgets.noninteractive.bg_stroke.color),
        StrokeKind::Inside,
    );
}
