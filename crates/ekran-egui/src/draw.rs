//! Draws a resolved component tree with egui.

use crate::icons;
use egui::{Align, Color32, CornerRadius, Frame, Layout, RichText, Stroke, Ui};
use ekran_core::Node;
use serde_json::Value;

/// A component the user activated this frame (e.g. a clicked Button).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activation {
    /// Component id.
    pub component_id: String,
    /// Data scope it was rendered at (pass to `Runtime::dispatch`).
    pub scope: String,
}

/// What drawing one frame produced.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct DrawOutput {
    /// Components activated this frame.
    pub activations: Vec<Activation>,
    /// Screen rectangles (points) of interactive components, for tests and
    /// accessibility tooling; choice options appear as `<id>:<value>`.
    pub hits: Vec<(Activation, egui::Rect)>,
    /// User input to write back: (absolute data-model pointer, value).
    pub writes: Vec<(String, Value)>,
    /// The button Enter activates: the first enabled primary button.
    pub default_button: Option<Activation>,
    /// A multi-line text field has focus (Enter types a newline there).
    pub multiline_focused: bool,
    /// A Modal's content is open (Escape closes it, not the window).
    pub modal_open: bool,
    /// Types of the components drawn as placeholders (unsupported or not
    /// yet arrived; the latter as an empty string), one entry per node.
    pub placeholders: Vec<String>,
    /// Assets that did not load: (URL, shortened; reason).
    pub asset_errors: Vec<(String, String)>,
}

/// Draws `node` and its children into `ui`.
pub fn draw(ui: &mut Ui, node: &Node) -> DrawOutput {
    let mut out = DrawOutput::default();
    draw_node(ui, node, &mut out);
    out
}

pub(crate) fn str_prop<'a>(node: &'a Node, key: &str) -> Option<&'a str> {
    node.props.get(key).and_then(Value::as_str)
}

fn draw_node(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    ui.push_id((&node.id, &node.scope), |ui| {
        match node.component.as_str() {
            "Text" => text(ui, node),
            "Row" => row(ui, node, out),
            "Column" => column(ui, node, out),
            "List" => {
                if str_prop(node, "direction") == Some("horizontal") {
                    row(ui, node, out);
                } else {
                    column(ui, node, out);
                }
            }
            "Card" => card(ui, node, out),
            "Button" => button(ui, node, out),
            "Divider" => {
                if str_prop(node, "axis") == Some("vertical") {
                    ui.add(egui::Separator::default().vertical());
                } else {
                    ui.add(egui::Separator::default().horizontal());
                }
            }
            "Icon" => icon(ui, node),
            "Tabs" => tabs(ui, node, out),
            "Modal" => modal(ui, node, out),
            "TextField" => crate::inputs::text_field(ui, node, out),
            "CheckBox" => crate::inputs::check_box(ui, node, out),
            "ChoicePicker" => crate::inputs::choice_picker(ui, node, out),
            "Slider" => crate::inputs::slider(ui, node, out),
            "DateTimeInput" => crate::inputs::date_time(ui, node, out),
            "Image" => crate::media::image(ui, node, out),
            "Video" => crate::media::video(ui, node, out),
            "AudioPlayer" => crate::media::audio(ui, node),
            "Table" => crate::dev::table(ui, node, out),
            "Code" => crate::dev::code(ui, node),
            "Progress" => crate::dev::progress(ui, node),
            "Diff" => crate::textblocks::diff(ui, node),
            "Log" => crate::textblocks::log(ui, node),
            "Tree" => crate::tree_chart::tree(ui, node, out),
            "Chart" => crate::tree_chart::chart(ui, node),
            other => placeholder(ui, other, out),
        }
    });
}

fn children(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    for child in &node.children {
        draw_node(ui, child, out);
    }
}

/// A2UI `align` (cross axis) → egui alignment and whether to stretch.
fn cross(node: &Node, default: Align) -> (Align, bool) {
    match str_prop(node, "align") {
        Some("start") => (Align::Min, false),
        Some("center") => (Align::Center, false),
        Some("end") => (Align::Max, false),
        Some("stretch") => (Align::Min, true),
        _ => (default, false),
    }
}

fn column(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    let (align, stretch) = cross(node, Align::Min);
    let layout = Layout::top_down(align).with_cross_justify(stretch);
    ui.with_layout(layout, |ui| children(ui, node, out));
}

fn row(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    let (align, _) = cross(node, Align::Center);
    let spread = matches!(
        str_prop(node, "justify"),
        Some("spaceBetween" | "spaceAround" | "spaceEvenly")
    );
    if spread && node.children.len() > 1 {
        // Equal columns: the last child is right-aligned, the others start
        // at their column's left edge (reads as a table grid).
        let n = node.children.len();
        ui.columns(n, |cols| {
            for (i, (col, child)) in cols.iter_mut().zip(&node.children).enumerate() {
                let initial = egui::vec2(col.available_width(), col.spacing().interact_size.y);
                let layout = if i == n - 1 {
                    Layout::right_to_left(align)
                } else {
                    Layout::left_to_right(align)
                };
                col.allocate_ui_with_layout(initial, layout, |ui| draw_node(ui, child, out));
            }
        });
        return;
    }
    let layout = match str_prop(node, "justify") {
        Some("end") => Layout::right_to_left(align),
        Some("center") => Layout::left_to_right(align).with_main_align(Align::Center),
        _ => Layout::left_to_right(align),
    };
    // Like `Ui::horizontal`: start one widget tall and grow with the
    // content, instead of taking all the remaining height.
    let initial = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(initial, layout.with_main_wrap(true), |ui| {
        if str_prop(node, "justify") == Some("end") {
            for child in node.children.iter().rev() {
                draw_node(ui, child, out);
            }
        } else {
            children(ui, node, out);
        }
    });
}

fn card(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    let visuals = ui.visuals().clone();
    Frame::new()
        .fill(visuals.faint_bg_color)
        .stroke(visuals.widgets.noninteractive.bg_stroke)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(12)
        .show(ui, |ui| {
            ui.with_layout(Layout::top_down(Align::Min), |ui| children(ui, node, out));
        });
}

/// Text with simple Markdown: `#`..`###` headings and `**bold**` lines.
fn text(ui: &mut Ui, node: &Node) {
    let raw = match node.props.get("text") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    };
    let caption = str_prop(node, "variant") == Some("caption");
    for line in raw.split('\n') {
        let (size, body) = match line {
            l if l.starts_with("### ") => (Some(16.0), &l[4..]),
            l if l.starts_with("## ") => (Some(19.0), &l[3..]),
            l if l.starts_with("# ") => (Some(23.0), &l[2..]),
            l => (None, l),
        };
        let bold = body.len() > 4 && body.starts_with("**") && body.ends_with("**");
        let body = if bold { &body[2..body.len() - 2] } else { body };
        let mut rich = RichText::new(body.replace("**", ""));
        if let Some(size) = size {
            rich = rich.size(size).strong().family(crate::fonts::bold());
        } else if caption {
            rich = rich.small().weak();
        }
        if bold {
            rich = rich.strong().family(crate::fonts::bold());
        }
        ui.add(egui::Label::new(rich).wrap());
    }
}

fn button(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    let variant = str_prop(node, "variant").unwrap_or("default");
    // Spec: a Button with a failing check is disabled.
    let enabled = !node.has_check_errors();
    if enabled && variant == "primary" && out.default_button.is_none() {
        out.default_button = Some(Activation {
            component_id: node.id.clone(),
            scope: node.scope.clone(),
        });
    }
    let label = node
        .children
        .first()
        .filter(|c| c.component == "Text")
        .and_then(|c| c.props.get("text"))
        .and_then(Value::as_str);
    let clicked = if let Some(label) = label {
        let mut rich = RichText::new(label);
        let mut button = egui::Button::new(rich.clone());
        match variant {
            "primary" => {
                rich = rich.color(Color32::WHITE).strong();
                button = egui::Button::new(rich).fill(primary_fill(ui));
            }
            "borderless" => button = button.frame(false),
            _ => {}
        }
        let response = ui.add_enabled(enabled, button);
        record_hit(out, node, response.rect);
        response.clicked()
    } else {
        // Composite child: draw it inside a clickable frame.
        let visuals = ui.visuals().clone();
        let inner = Frame::new()
            .fill(if variant == "primary" {
                primary_fill(ui)
            } else {
                visuals.widgets.inactive.bg_fill
            })
            .stroke(if variant == "borderless" {
                Stroke::NONE
            } else {
                visuals.widgets.inactive.bg_stroke
            })
            .corner_radius(visuals.widgets.inactive.corner_radius)
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| children(ui, node, out));
        ui.interact(
            inner.response.rect,
            ui.scope_id().with("button"),
            egui::Sense::click(),
        )
        .clicked()
    };
    if clicked {
        out.activations.push(Activation {
            component_id: node.id.clone(),
            scope: node.scope.clone(),
        });
    }
}

pub(crate) fn record_hit(out: &mut DrawOutput, node: &Node, rect: egui::Rect) {
    out.hits.push((
        Activation {
            component_id: node.id.clone(),
            scope: node.scope.clone(),
        },
        rect,
    ));
}

/// Fill of primary buttons: the selection colour, dark enough for white
/// text in both themes.
fn primary_fill(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        ui.visuals().selection.bg_fill
    } else {
        ui.visuals().selection.stroke.color
    }
}

fn tabs(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    let titles: Vec<String> = node
        .props
        .get("tabs")
        .and_then(Value::as_array)
        .map(|tabs| {
            tabs.iter()
                .map(|t| match t.get("title") {
                    Some(Value::String(s)) => s.clone(),
                    Some(Value::Null) | None => String::new(),
                    Some(other) => other.to_string(),
                })
                .collect()
        })
        .unwrap_or_default();
    let id = ui.scope_id().with("selected_tab");
    let mut selected = ui
        .data(|d| d.get_temp::<usize>(id))
        .unwrap_or(0)
        .min(node.children.len().saturating_sub(1));
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            for (index, title) in titles.iter().enumerate().take(node.children.len()) {
                let response = ui.selectable_label(index == selected, title);
                out.hits.push((
                    Activation {
                        component_id: format!("{}:{index}", node.id),
                        scope: node.scope.clone(),
                    },
                    response.rect,
                ));
                if response.clicked() {
                    selected = index;
                    ui.data_mut(|d| d.insert_temp(id, index));
                }
            }
        });
        ui.separator();
        if let Some(child) = node.children.get(selected) {
            draw_node(ui, child, out);
        }
    });
}

/// Modal: the trigger opens the content in a modal window. Activating the
/// trigger only opens it; the trigger's own event is not sent (D-018).
fn modal(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    let id = ui.scope_id().with("modal_open");
    let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if let Some(trigger) = node.children.first() {
        let mut inner = DrawOutput::default();
        let response = ui.scope(|ui| draw_node(ui, trigger, &mut inner)).response;
        if !inner.activations.is_empty() {
            open = true;
        }
        inner.activations.clear();
        record_hit(out, node, response.rect);
        merge(out, inner);
    }
    if open {
        if let Some(content) = node.children.get(1) {
            out.modal_open = true;
            let mut inner = DrawOutput::default();
            let shown = egui::Modal::new(ui.scope_id().with("modal")).show(ui.ctx(), |ui| {
                ui.set_max_width(ui.ctx().content_rect().width() * 0.8);
                draw_node(ui, content, &mut inner);
                ui.add_space(8.0);
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| ui.button("Close"))
                    .inner
            });
            let close = &shown.inner;
            let closed = close.clicked() || shown.should_close();
            out.hits.push((
                Activation {
                    component_id: format!("{}:close", node.id),
                    scope: node.scope.clone(),
                },
                close.rect,
            ));
            merge(out, inner);
            if closed {
                open = false;
            }
        }
    }
    ui.data_mut(|d| d.insert_temp(id, open));
}

/// Adds what a nested draw produced to `out`.
fn merge(out: &mut DrawOutput, inner: DrawOutput) {
    out.activations.extend(inner.activations);
    out.hits.extend(inner.hits);
    out.writes.extend(inner.writes);
    out.placeholders.extend(inner.placeholders);
    out.asset_errors.extend(inner.asset_errors);
    if out.default_button.is_none() {
        out.default_button = inner.default_button;
    }
    out.multiline_focused |= inner.multiline_focused;
    out.modal_open |= inner.modal_open;
}

fn icon(ui: &mut Ui, node: &Node) {
    let name = str_prop(node, "name").unwrap_or_default();
    match icons::glyph(name) {
        Some(glyph) => ui.label(RichText::new(glyph).size(18.0)),
        None if name.is_empty() => ui.label(RichText::new("◆").size(18.0).weak()),
        None => ui.label(RichText::new(format!("[{name}]")).small().weak()),
    };
}

fn placeholder(ui: &mut Ui, component: &str, out: &mut DrawOutput) {
    out.placeholders.push(component.to_owned());
    let visuals = ui.visuals().clone();
    let label = if component.is_empty() {
        "…"
    } else {
        component
    };
    Frame::new()
        .stroke(Stroke::new(1.0, visuals.weak_text_color()))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.label(RichText::new(label).small().weak().monospace());
        });
}
