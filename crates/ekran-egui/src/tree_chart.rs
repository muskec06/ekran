//! Dev catalog: Tree (collapsible nested items) and Chart (line or bar,
//! painted directly; no plotting crate).

use crate::draw::{str_prop, Activation, DrawOutput};
use egui::{pos2, vec2, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui};
use ekran_core::Node;
use serde_json::Value;

pub(crate) fn tree(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    let nodes: &[Value] = match node.props.get("nodes") {
        Some(Value::Array(nodes)) => nodes,
        _ => &[],
    };
    let action = node
        .props
        .get("action")
        .is_some_and(|a| a.get("event").is_some());
    let base = node.bindings.get("nodes").cloned();
    let context = TreeContext { node, action, base };
    ui.vertical(|ui| {
        for (i, item) in nodes.iter().enumerate() {
            tree_item(ui, &context, item, &i.to_string(), &format!("/{i}"), out);
        }
    });
}

struct TreeContext<'a> {
    node: &'a Node,
    action: bool,
    base: Option<String>,
}

/// One tree node; `path` names it in hits (`0/2`), `pointer` in the data
/// model relative to the bound list (`/0/children/2`).
fn tree_item(
    ui: &mut Ui,
    context: &TreeContext,
    item: &Value,
    path: &str,
    pointer: &str,
    out: &mut DrawOutput,
) {
    let label = match item.get("label") {
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    };
    let children: &[Value] = match item.get("children") {
        Some(Value::Array(c)) if !c.is_empty() => c,
        _ => &[],
    };
    let id = &context.node.id;
    if children.is_empty() {
        let response = if context.action {
            ui.add(egui::Button::new(label).frame(false))
                .on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            ui.label(label)
        };
        if context.action {
            let scope = context
                .base
                .as_ref()
                .map_or_else(|| context.node.scope.clone(), |b| format!("{b}{pointer}"));
            out.hits.push((
                Activation {
                    component_id: format!("{id}:{path}"),
                    scope: scope.clone(),
                },
                response.rect,
            ));
            if response.clicked() {
                out.activations.push(Activation {
                    component_id: id.clone(),
                    scope,
                });
            }
        }
        return;
    }
    let expanded = item
        .get("expanded")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let shown = egui::CollapsingHeader::new(label)
        .id_salt((id, path))
        .default_open(expanded)
        .show(ui, |ui| {
            for (i, child) in children.iter().enumerate() {
                tree_item(
                    ui,
                    context,
                    child,
                    &format!("{path}/{i}"),
                    &format!("{pointer}/children/{i}"),
                    out,
                );
            }
        });
    out.hits.push((
        Activation {
            component_id: format!("{id}:toggle:{path}"),
            scope: context.node.scope.clone(),
        },
        shown.header_response.rect,
    ));
}

const PALETTE: [Color32; 5] = [
    Color32::from_rgb(59, 130, 246),
    Color32::from_rgb(245, 158, 11),
    Color32::from_rgb(16, 185, 129),
    Color32::from_rgb(239, 68, 68),
    Color32::from_rgb(139, 92, 246),
];

const CHART_HEIGHT: f32 = 180.0;

/// A step of 1, 2 or 5 × 10ⁿ that splits `span` into about four parts.
fn nice_step(span: f64) -> f64 {
    if span <= 0.0 || !span.is_finite() {
        return 1.0;
    }
    let raw = span / 4.0;
    let magnitude = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * magnitude)
        .find(|s| *s >= raw)
        .unwrap_or(10.0 * magnitude)
}

fn tick_text(value: f64) -> String {
    if value.abs() >= 1e6 || (value != 0.0 && value.abs() < 1e-3) {
        return format!("{value:e}");
    }
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// (name, values) of each series; non-numbers become gaps (`None`).
fn series(node: &Node) -> Vec<(String, Vec<Option<f64>>)> {
    let Some(Value::Array(items)) = node.props.get("series") else {
        return Vec::new();
    };
    items
        .iter()
        .map(|s| {
            let name = s
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let values = match s.get("values") {
                Some(Value::Array(v)) => v.iter().map(Value::as_f64).collect(),
                _ => Vec::new(),
            };
            (name, values)
        })
        .collect()
}

pub(crate) fn chart(ui: &mut Ui, node: &Node) {
    let visuals = ui.visuals().clone();
    let all = series(node);
    let labels: Vec<String> = match node.props.get("labels") {
        Some(Value::Array(l)) => l
            .iter()
            .map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_owned))
            .collect(),
        _ => Vec::new(),
    };
    let bar = str_prop(node, "kind") == Some("bar");
    if let Some(title) = str_prop(node, "title").filter(|t| !t.is_empty()) {
        ui.label(
            egui::RichText::new(title)
                .family(crate::fonts::bold())
                .size(13.0),
        );
    }
    if all.len() > 1 || all.first().is_some_and(|(n, _)| !n.is_empty()) {
        ui.horizontal_wrapped(|ui| {
            for (i, (name, _)) in all.iter().enumerate() {
                let (dot, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                ui.painter()
                    .rect_filled(dot, 2.0, PALETTE[i % PALETTE.len()]);
                ui.label(egui::RichText::new(name).small());
                ui.add_space(8.0);
            }
        });
    }
    let count = all
        .iter()
        .map(|(_, v)| v.len())
        .max()
        .unwrap_or(0)
        .max(labels.len());
    let values = all.iter().flat_map(|(_, v)| v.iter().flatten().copied());
    let (lo, hi) = values.fold((0.0f64, 0.0f64), |(lo, hi), v| (lo.min(v), hi.max(v)));
    let step = nice_step(hi - lo);
    let lo = (lo / step).floor() * step;
    let hi = ((hi / step).ceil() * step).max(lo + step);
    let small = FontId::proportional(10.0);
    let ticks: Vec<f64> = (0..)
        .map(|i| lo + step * f64::from(i))
        .take_while(|t| *t <= hi + step * 1e-9)
        .collect();
    let tick_w = ticks
        .iter()
        .map(|t| {
            ui.painter()
                .layout_no_wrap(tick_text(*t), small.clone(), Color32::BLACK)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), CHART_HEIGHT), Sense::hover());
    let painter = ui.painter_at(rect);
    let plot = Rect::from_min_max(
        pos2(rect.min.x + tick_w + 8.0, rect.min.y + 6.0),
        pos2(rect.max.x - 4.0, rect.max.y - 18.0),
    );
    let y_of = |v: f64| plot.max.y - ((v - lo) / (hi - lo)) as f32 * plot.height();
    let grid = Stroke::new(1.0, visuals.widgets.noninteractive.bg_stroke.color);
    for tick in &ticks {
        let y = y_of(*tick);
        painter.hline(plot.x_range(), y, grid);
        painter.text(
            pos2(plot.min.x - 6.0, y),
            Align2::RIGHT_CENTER,
            tick_text(*tick),
            small.clone(),
            visuals.weak_text_color(),
        );
    }
    if count == 0 {
        return;
    }
    let band = plot.width() / count as f32;
    let x_of = |i: usize| plot.min.x + band * (i as f32 + 0.5);
    // Every k-th label, so that labels do not overlap.
    let label_w = labels
        .iter()
        .map(|l| {
            ui.painter()
                .layout_no_wrap(l.clone(), small.clone(), Color32::BLACK)
                .size()
                .x
        })
        .fold(0.0, f32::max)
        + 6.0;
    let every = ((label_w / band).ceil() as usize).max(1);
    for (i, label) in labels.iter().enumerate().step_by(every) {
        painter.text(
            pos2(x_of(i), plot.max.y + 3.0),
            Align2::CENTER_TOP,
            label,
            small.clone(),
            visuals.weak_text_color(),
        );
    }
    let zero = y_of(0.0f64.clamp(lo, hi));
    for (s, (_, values)) in all.iter().enumerate() {
        let color = PALETTE[s % PALETTE.len()];
        if bar {
            let group = band * 0.7;
            let width = group / all.len() as f32;
            for (i, v) in values.iter().enumerate() {
                let Some(v) = v else { continue };
                let x = x_of(i) - group / 2.0 + width * s as f32;
                let y = y_of(*v);
                let r = Rect::from_x_y_ranges(x + 1.0..=x + width - 1.0, y.min(zero)..=y.max(zero));
                painter.rect_filled(r, 1.0, color);
            }
        } else {
            let mut run: Vec<Pos2> = Vec::new();
            let flush = |run: &mut Vec<Pos2>| {
                if run.len() > 1 {
                    painter.add(Shape::line(std::mem::take(run), Stroke::new(2.0, color)));
                }
                run.clear();
            };
            for (i, v) in values.iter().enumerate() {
                match v {
                    Some(v) => {
                        let p = pos2(x_of(i), y_of(*v));
                        painter.circle_filled(p, 2.5, color);
                        run.push(p);
                    }
                    None => flush(&mut run),
                }
            }
            flush(&mut run);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nice_steps() {
        assert_eq!(nice_step(100.0), 50.0);
        assert_eq!(nice_step(7.0), 2.0);
        assert_eq!(nice_step(0.9), 0.5);
        assert_eq!(nice_step(0.0), 1.0);
        assert_eq!(tick_text(2.5), "2.5");
        assert_eq!(tick_text(100.0), "100");
        assert_eq!(tick_text(-0.0), "0");
    }
}
