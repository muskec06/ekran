//! Input components: values come from the data model each frame and user
//! edits go back as writes (two-way binding), applied by the session.

use crate::draw::{record_hit, str_prop};
use crate::DrawOutput;
use egui::{RichText, Ui};
use ekran_core::{coerce_bool, Node};
use serde_json::Value;

fn label(ui: &mut Ui, node: &Node) {
    if let Some(text) = str_prop(node, "label").filter(|t| !t.is_empty()) {
        ui.label(RichText::new(text).small());
    }
}

/// Queues `value` for the property's binding; literal values stay as sent.
fn write(out: &mut DrawOutput, node: &Node, prop: &str, value: Value) {
    if let Some(path) = node.bindings.get(prop) {
        out.writes.push((path.clone(), value));
    }
}

fn touched_id(ui: &Ui) -> egui::Id {
    ui.scope_id().with("touched")
}

fn mark_touched(ui: &Ui) {
    let id = touched_id(ui);
    ui.data_mut(|d| d.insert_temp(id, true));
}

/// Shows failing checks once the user has changed the field.
fn check_messages(ui: &mut Ui, node: &Node) {
    let touched = ui.data(|d| d.get_temp::<bool>(touched_id(ui)).unwrap_or(false));
    if !touched {
        return;
    }
    for failure in &node.check_failures {
        let color = match failure.severity.as_str() {
            "error" => ui.visuals().error_fg_color,
            "warning" => ui.visuals().warn_fg_color,
            _ => ui.visuals().weak_text_color(),
        };
        ui.label(RichText::new(&failure.message).small().color(color));
    }
}

fn value_text(node: &Node) -> String {
    match node.props.get("value") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

pub(crate) fn text_field(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    ui.vertical(|ui| {
        label(ui, node);
        let variant = str_prop(node, "variant").unwrap_or("shortText");
        let mut text = value_text(node);
        let mut edit = if variant == "longText" {
            egui::TextEdit::multiline(&mut text).desired_rows(3)
        } else {
            egui::TextEdit::singleline(&mut text)
        };
        if let Some(hint) = str_prop(node, "placeholder") {
            edit = edit.hint_text(hint);
        }
        edit = edit
            .password(variant == "obscured")
            .desired_width(f32::INFINITY);
        let response = ui.add(edit);
        record_hit(out, node, response.rect);
        if variant == "longText" && response.has_focus() {
            out.multiline_focused = true;
        }
        if response.changed() {
            mark_touched(ui);
            write(out, node, "value", Value::String(text));
        }
        check_messages(ui, node);
    });
}

pub(crate) fn check_box(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    ui.vertical(|ui| {
        let mut checked = node.props.get("value").is_some_and(coerce_bool);
        let text = str_prop(node, "label").unwrap_or_default().to_owned();
        let response = ui.checkbox(&mut checked, text);
        record_hit(out, node, response.rect);
        if response.changed() {
            mark_touched(ui);
            write(out, node, "value", Value::Bool(checked));
        }
        check_messages(ui, node);
    });
}

pub(crate) fn choice_picker(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    ui.vertical(|ui| {
        label(ui, node);
        let multiple = str_prop(node, "variant") == Some("multipleSelection");
        let chips = str_prop(node, "displayStyle") == Some("chips");
        let mut selected: Vec<String> = match node.props.get("value") {
            Some(Value::Array(items)) => items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
            Some(Value::String(s)) => vec![s.clone()],
            _ => Vec::new(),
        };
        let options: Vec<(String, String)> = node
            .props
            .get("options")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|o| {
                        let value = o.get("value")?.as_str()?.to_owned();
                        let text = o.get("label").and_then(Value::as_str).unwrap_or(&value);
                        Some((text.to_owned(), value))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let filter_id = ui.scope_id().with("filter");
        let mut filter = ui.data(|d| d.get_temp::<String>(filter_id).unwrap_or_default());
        let filterable = node.props.get("filterable").and_then(Value::as_bool) == Some(true);
        if filterable
            && ui
                .add(egui::TextEdit::singleline(&mut filter).hint_text("Filter"))
                .changed()
        {
            ui.data_mut(|d| d.insert_temp(filter_id, filter.clone()));
        }
        let mut changed = false;
        let layout = if chips {
            egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true)
        } else {
            egui::Layout::top_down(egui::Align::Min)
        };
        let initial = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
        let inner = ui.allocate_ui_with_layout(initial, layout, |ui| {
            let needle = filter.to_lowercase();
            for (text, value) in &options {
                if !needle.is_empty() && !text.to_lowercase().contains(&needle) {
                    continue;
                }
                let on = selected.contains(value);
                let response = if chips {
                    ui.selectable_label(on, text)
                } else if multiple {
                    let mut v = on;
                    ui.checkbox(&mut v, text)
                } else {
                    ui.radio(on, text)
                };
                let clicked = response.clicked();
                out.hits.push((
                    crate::Activation {
                        component_id: format!("{}:{value}", node.id),
                        scope: node.scope.clone(),
                    },
                    response.rect,
                ));
                if clicked {
                    changed = true;
                    if multiple {
                        if on {
                            selected.retain(|s| s != value);
                        } else {
                            selected.push(value.clone());
                        }
                    } else {
                        selected = vec![value.clone()];
                    }
                }
            }
        });
        record_hit(out, node, inner.response.rect);
        if changed {
            mark_touched(ui);
            write(
                out,
                node,
                "value",
                Value::Array(selected.into_iter().map(Value::String).collect()),
            );
        }
        check_messages(ui, node);
    });
}

pub(crate) fn slider(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    ui.vertical(|ui| {
        label(ui, node);
        let min = node.props.get("min").and_then(Value::as_f64).unwrap_or(0.0);
        let max = node
            .props
            .get("max")
            .and_then(Value::as_f64)
            .unwrap_or(100.0);
        let (min, max) = if max > min {
            (min, max)
        } else {
            (min, min + 1.0)
        };
        let mut value = node
            .props
            .get("value")
            .and_then(Value::as_f64)
            .unwrap_or(min)
            .clamp(min, max);
        let mut slider = egui::Slider::new(&mut value, min..=max);
        if let Some(steps) = node
            .props
            .get("steps")
            .and_then(Value::as_u64)
            .filter(|s| *s > 0)
        {
            slider = slider.step_by((max - min) / steps as f64);
        }
        let response = ui.add(slider);
        record_hit(out, node, response.rect);
        if response.changed() {
            mark_touched(ui);
            let number = serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number);
            write(out, node, "value", number);
        }
        check_messages(ui, node);
    });
}

/// Date/time as ISO 8601 text (`YYYY-MM-DD`, `HH:MM`, or both joined by
/// `T`); no picker widget yet.
pub(crate) fn date_time(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    ui.vertical(|ui| {
        label(ui, node);
        let date = node
            .props
            .get("enableDate")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let time = node
            .props
            .get("enableTime")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let hint = match (date, time) {
            (true, true) => "YYYY-MM-DDTHH:MM",
            (false, true) => "HH:MM",
            _ => "YYYY-MM-DD",
        };
        let mut text = value_text(node);
        let response = ui.add(
            egui::TextEdit::singleline(&mut text)
                .hint_text(hint)
                .desired_width(180.0),
        );
        record_hit(out, node, response.rect);
        if response.changed() {
            mark_touched(ui);
            write(out, node, "value", Value::String(text));
        }
        check_messages(ui, node);
    });
}
