//! Terminal fallback (D-027): where no window can open (SSH, containers),
//! `show` prints the surface as text, asks for each input, then offers the
//! buttons as a numbered menu, and returns the same [`Outcome`] as a window.
//!
//! Not a TUI: one pass top to bottom, read line by line.

use crate::{Activation, Outcome, Session};
use ekran_core::{coerce_bool, Node};
use serde_json::Value;
use std::io::{BufRead, Write};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Whether a window can open here: on Linux and the BSDs that needs an X11
/// or Wayland display; macOS and Windows always have one (outside services).
pub fn display_available() -> bool {
    if cfg!(any(target_os = "macos", target_os = "windows")) {
        return true;
    }
    ["DISPLAY", "WAYLAND_DISPLAY"]
        .iter()
        .any(|v| std::env::var_os(v).is_some_and(|x| !x.is_empty()))
}

/// How a terminal can show the headless PNG inline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageProtocol {
    /// kitty graphics protocol (kitty, WezTerm, Ghostty).
    Kitty,
    /// iTerm2 inline images (iTerm2, WezTerm).
    Iterm2,
}

/// The inline-image protocol the environment says the terminal speaks.
pub fn detect_image_protocol() -> Option<ImageProtocol> {
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    if !var("KITTY_WINDOW_ID").is_empty() || var("TERM") == "xterm-kitty" {
        Some(ImageProtocol::Kitty)
    } else if var("TERM_PROGRAM") == "iTerm.app" {
        Some(ImageProtocol::Iterm2)
    } else {
        None
    }
}

/// Escape sequence that shows `png` inline.
pub fn inline_image(png: &[u8], protocol: ImageProtocol) -> String {
    let data = ekran_core::base64::encode(png);
    match protocol {
        ImageProtocol::Iterm2 => format!(
            "\x1b]1337;File=inline=1;size={};preserveAspectRatio=1:{data}\x07\n",
            png.len()
        ),
        ImageProtocol::Kitty => {
            // Chunks of at most 4096 base64 bytes; m=1 means more follow.
            let chunks: Vec<&[u8]> = data.as_bytes().chunks(4096).collect();
            let mut out = String::new();
            for (i, chunk) in chunks.iter().enumerate() {
                let more = u8::from(i + 1 < chunks.len());
                let head = if i == 0 {
                    format!("f=100,a=T,m={more}")
                } else {
                    format!("m={more}")
                };
                out.push_str(&format!(
                    "\x1b_G{head};{}\x1b\\",
                    std::str::from_utf8(chunk).unwrap_or_default()
                ));
            }
            out.push('\n');
            out
        }
    }
}

/// Options for [`show_terminal`].
#[derive(Debug, Clone, Default)]
pub struct TerminalOptions {
    /// Use ANSI bold/dim/colour (when writing to a real terminal).
    pub color: bool,
    /// Also show the headless PNG inline with this protocol.
    pub image: Option<ImageProtocol>,
    /// Give up after this long without an answer.
    pub timeout: Option<Duration>,
}

/// Text of one surface plus what the user can answer.
struct Render {
    lines: Vec<String>,
    inputs: Vec<Node>,
    buttons: Vec<Node>,
    color: bool,
}

impl Render {
    fn style(&self, code: &str, text: &str) -> String {
        if self.color && !text.is_empty() {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }
}

fn prop<'a>(node: &'a Node, key: &str) -> &'a str {
    node.props.get(key).and_then(Value::as_str).unwrap_or("")
}

fn plain(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// The text a Button shows: its child's text.
fn button_label(node: &Node) -> String {
    node.children
        .first()
        .map(|c| prop(c, "text").replace("**", ""))
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| node.id.clone())
}

fn has_event(node: &Node) -> bool {
    node.props
        .get("action")
        .is_some_and(|a| a.get("event").is_some())
}

fn render(node: &Node, r: &mut Render) {
    let sub = |n: &Node, r: &mut Render| render(n, r);
    match node.component.as_str() {
        "Text" => {
            let caption = prop(node, "variant") == "caption";
            for line in plain(node.props.get("text")).split('\n') {
                let heading = line.trim_start_matches('#');
                let (text, code) = if heading.len() < line.len() && heading.starts_with(' ') {
                    (heading.trim().to_owned(), "1")
                } else if line.starts_with("**") && line.ends_with("**") && line.len() > 4 {
                    (line[2..line.len() - 2].to_owned(), "1")
                } else if caption {
                    (line.replace("**", ""), "2")
                } else {
                    (line.replace("**", ""), "")
                };
                let styled = if code.is_empty() {
                    text
                } else {
                    r.style(code, &text)
                };
                r.lines.push(styled);
            }
        }
        "Row" | "List" if node.component == "Row" || prop(node, "direction") == "horizontal" => {
            let mut parts = Vec::new();
            let mut stacked = false;
            for child in &node.children {
                let mut inner = Render {
                    lines: Vec::new(),
                    inputs: Vec::new(),
                    buttons: Vec::new(),
                    color: r.color,
                };
                inner.buttons = std::mem::take(&mut r.buttons);
                inner.inputs = std::mem::take(&mut r.inputs);
                sub(child, &mut inner);
                r.buttons = inner.buttons;
                r.inputs = inner.inputs;
                let lines: Vec<String> =
                    inner.lines.into_iter().filter(|l| !l.is_empty()).collect();
                if lines.len() > 1 {
                    stacked = true;
                }
                parts.push(lines);
            }
            if stacked {
                r.lines.extend(parts.into_iter().flatten());
            } else {
                let line: Vec<String> = parts.into_iter().flatten().collect();
                r.lines.push(line.join("   "));
            }
        }
        "Column" | "List" => node.children.iter().for_each(|c| sub(c, r)),
        "Card" => {
            let mut inner = Render {
                lines: Vec::new(),
                inputs: std::mem::take(&mut r.inputs),
                buttons: std::mem::take(&mut r.buttons),
                color: r.color,
            };
            node.children.iter().for_each(|c| sub(c, &mut inner));
            r.inputs = inner.inputs;
            r.buttons = inner.buttons;
            r.lines.push(String::new());
            r.lines
                .extend(inner.lines.into_iter().map(|l| format!("  {l}")));
            r.lines.push(String::new());
        }
        "Divider" => r.lines.push(r.style("2", &"─".repeat(40))),
        "Icon" => r.lines.push(
            crate::icons::glyph(prop(node, "name"))
                .unwrap_or("◆")
                .to_owned(),
        ),
        "Button" => {
            if has_event(node) {
                r.buttons.push(node.clone());
                let number = r.buttons.len();
                let label = button_label(node);
                let mut text = format!("[{number}] {label}");
                if node.has_check_errors() {
                    text.push_str(" (disabled)");
                    text = r.style("2", &text);
                } else if prop(node, "variant") == "primary" {
                    text = r.style("1", &text);
                }
                r.lines.push(text);
            } else {
                r.lines.push(format!("[{}]", button_label(node)));
            }
        }
        "TextField" | "CheckBox" | "ChoicePicker" | "Slider" | "DateTimeInput" => {
            r.inputs.push(node.clone());
            let label = match prop(node, "label") {
                "" => node.id.as_str(),
                l => l,
            };
            let value = input_value_text(node);
            r.lines.push(format!("{}: {value}", r.style("2", label)));
        }
        "Tabs" => {
            let titles: Vec<String> = node
                .props
                .get("tabs")
                .and_then(Value::as_array)
                .map(|t| t.iter().map(|t| plain(t.get("title"))).collect())
                .unwrap_or_default();
            for (i, child) in node.children.iter().enumerate() {
                let title = titles.get(i).cloned().unwrap_or_default();
                r.lines.push(r.style("1", &format!("── {title} ──")));
                sub(child, r);
            }
        }
        "Modal" => {
            // Trigger (it only opens the content), then the content.
            if let Some(content) = node.children.get(1) {
                if let Some(trigger) = node.children.first() {
                    r.lines.push(format!("▸ {}", button_label(trigger)));
                }
                sub(content, r);
            }
        }
        "Image" => r.lines.push(r.style(
            "2",
            &format!(
                "[image: {}]",
                match prop(node, "description") {
                    "" => prop(node, "url"),
                    d => d,
                }
            ),
        )),
        "Video" => r
            .lines
            .push(r.style("2", &format!("[video: {}]", prop(node, "url")))),
        "AudioPlayer" => r.lines.push(r.style(
            "2",
            &format!(
                "[audio: {} {}]",
                prop(node, "description"),
                prop(node, "url")
            ),
        )),
        "Table" => table(node, r),
        "Code" => {
            let start = node
                .props
                .get("startLine")
                .and_then(Value::as_u64)
                .unwrap_or(1);
            let numbers = node.props.get("lineNumbers").and_then(Value::as_bool) != Some(false);
            let code = plain(node.props.get("code"));
            let lines: Vec<&str> = code.trim_end_matches('\n').split('\n').collect();
            let width = (start + lines.len() as u64).to_string().len();
            for (i, line) in lines.iter().enumerate() {
                let line = line.replace('\t', "    ");
                if numbers {
                    let n = r.style("2", &format!("{:>width$} │", start + i as u64));
                    r.lines.push(format!("{n} {line}"));
                } else {
                    r.lines.push(format!("  {line}"));
                }
            }
        }
        "Diff" => {
            if !prop(node, "title").is_empty() {
                r.lines.push(r.style("1", prop(node, "title")));
            }
            for line in plain(node.props.get("diff")).lines() {
                let code = if line.starts_with("+++") || line.starts_with("---") {
                    "1"
                } else if line.starts_with('+') {
                    "32"
                } else if line.starts_with('-') {
                    "31"
                } else if line.starts_with("@@") {
                    "36"
                } else {
                    ""
                };
                let text = if code.is_empty() {
                    line.to_owned()
                } else {
                    r.style(code, line)
                };
                r.lines.push(text);
            }
        }
        "Log" => {
            let items: Vec<Value> = node
                .props
                .get("lines")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let tail = node
                .props
                .get("tail")
                .and_then(Value::as_u64)
                .unwrap_or(200) as usize;
            let skip = items.len().saturating_sub(tail.max(1));
            if skip > 0 {
                r.lines
                    .push(r.style("2", &format!("… {skip} earlier lines")));
            }
            for item in &items[skip..] {
                let (text, level, time) = match item {
                    Value::Object(o) => (
                        plain(o.get("text")),
                        plain(o.get("level")),
                        plain(o.get("time")),
                    ),
                    other => (plain(Some(other)), String::new(), String::new()),
                };
                let code = match level.as_str() {
                    "error" => "31",
                    "warn" | "warning" => "33",
                    "debug" => "2",
                    _ => "",
                };
                let mut line = String::new();
                if !time.is_empty() {
                    line.push_str(&time);
                    line.push(' ');
                }
                if !level.is_empty() {
                    line.push_str(&format!("{:<5} ", level.to_uppercase()));
                }
                line.push_str(&text);
                let line = if code.is_empty() {
                    line
                } else {
                    r.style(code, &line)
                };
                r.lines.push(line);
            }
        }
        "Progress" => {
            let max = node
                .props
                .get("max")
                .and_then(Value::as_f64)
                .filter(|m| *m > 0.0)
                .unwrap_or(1.0);
            let label = prop(node, "label");
            match node.props.get("value").and_then(Value::as_f64) {
                Some(v) => {
                    let f = (v / max).clamp(0.0, 1.0);
                    let filled = (f * 20.0).round() as usize;
                    r.lines.push(
                        format!(
                            "{label} [{}{}] {:.0} %",
                            "█".repeat(filled),
                            "░".repeat(20 - filled),
                            f * 100.0
                        )
                        .trim_start()
                        .to_owned(),
                    );
                }
                None => r.lines.push(format!("{label} […]").trim_start().to_owned()),
            }
        }
        "Tree" => {
            fn walk(items: &[Value], depth: usize, r: &mut Render) {
                for item in items {
                    let label = plain(item.get("label"));
                    let children = item.get("children").and_then(Value::as_array);
                    let mark = if children.is_some_and(|c| !c.is_empty()) {
                        "▾"
                    } else {
                        "•"
                    };
                    r.lines
                        .push(format!("{}{mark} {label}", "  ".repeat(depth)));
                    if let Some(children) = children {
                        walk(children, depth + 1, r);
                    }
                }
            }
            if let Some(items) = node.props.get("nodes").and_then(Value::as_array) {
                walk(items, 0, r);
            }
        }
        "Chart" => {
            let title = prop(node, "title");
            r.lines
                .push(r.style("1", format!("Chart: {title}").trim_end_matches(": ")));
            let labels: Vec<String> = node
                .props
                .get("labels")
                .and_then(Value::as_array)
                .map(|l| l.iter().map(|v| plain(Some(v))).collect())
                .unwrap_or_default();
            if !labels.is_empty() {
                r.lines
                    .push(r.style("2", &format!("  {}", labels.join(", "))));
            }
            for series in node
                .props
                .get("series")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let values: Vec<String> = series
                    .get("values")
                    .and_then(Value::as_array)
                    .map(|v| {
                        v.iter()
                            .map(|x| {
                                if x.is_null() {
                                    "–".into()
                                } else {
                                    plain(Some(x))
                                }
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let name = plain(series.get("name"));
                r.lines.push(format!(
                    "  {}{}",
                    if name.is_empty() {
                        String::new()
                    } else {
                        format!("{name}: ")
                    },
                    values.join(", ")
                ));
            }
        }
        "" => r.lines.push("…".into()),
        other => r.lines.push(r.style("2", &format!("[{other}]"))),
    }
}

fn table(node: &Node, r: &mut Render) {
    let columns: Vec<(String, String, bool)> = node
        .props
        .get("columns")
        .and_then(Value::as_array)
        .map(|c| {
            c.iter()
                .filter_map(|c| {
                    let key = c.get("key")?.as_str()?.to_owned();
                    let header = c
                        .get("header")
                        .and_then(Value::as_str)
                        .unwrap_or(&key)
                        .to_owned();
                    let right = c.get("align").and_then(Value::as_str) == Some("end");
                    Some((key, header, right))
                })
                .collect()
        })
        .unwrap_or_default();
    let rows: Vec<Vec<String>> = node
        .props
        .get("rows")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| columns.iter().map(|(k, _, _)| plain(row.get(k))).collect())
                .collect()
        })
        .unwrap_or_default();
    let widths: Vec<usize> = columns
        .iter()
        .enumerate()
        .map(|(i, (_, h, _))| {
            rows.iter()
                .map(|r| r[i].chars().count())
                .fold(h.chars().count(), usize::max)
        })
        .collect();
    let cell = |text: &str, i: usize| {
        let pad = widths[i].saturating_sub(text.chars().count());
        if columns[i].2 {
            format!("{}{text}", " ".repeat(pad))
        } else {
            format!("{text}{}", " ".repeat(pad))
        }
    };
    let header: Vec<String> = columns
        .iter()
        .enumerate()
        .map(|(i, (_, h, _))| cell(h, i))
        .collect();
    r.lines.push(r.style("1", header.join("  ").trim_end()));
    r.lines.push(r.style(
        "2",
        &"─".repeat(widths.iter().sum::<usize>() + 2 * widths.len().saturating_sub(1)),
    ));
    for row in &rows {
        let cells: Vec<String> = row.iter().enumerate().map(|(i, t)| cell(t, i)).collect();
        r.lines.push(cells.join("  ").trim_end().to_owned());
    }
}

fn input_value_text(node: &Node) -> String {
    match node.component.as_str() {
        "CheckBox" => if node.props.get("value").is_some_and(coerce_bool) {
            "[x]"
        } else {
            "[ ]"
        }
        .into(),
        "ChoicePicker" => match node.props.get("value") {
            Some(Value::Array(items)) => items
                .iter()
                .map(|v| plain(Some(v)))
                .collect::<Vec<_>>()
                .join(", "),
            other => plain(other),
        },
        _ => plain(node.props.get("value")),
    }
}

/// Lines from the user, with a deadline; `None` at the end of input or the
/// timeout (`Err(())`).
struct Lines {
    rx: mpsc::Receiver<String>,
    deadline: Option<Instant>,
}

impl Lines {
    fn next(&self) -> Result<Option<String>, ()> {
        let line = match self.deadline {
            None => self.rx.recv().ok(),
            Some(deadline) => match self
                .rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                Ok(line) => Some(line),
                Err(mpsc::RecvTimeoutError::Timeout) => return Err(()),
                Err(mpsc::RecvTimeoutError::Disconnected) => None,
            },
        };
        Ok(line.map(|l| l.trim_end_matches(['\r', '\n']).to_owned()))
    }
}

enum Answer {
    Line(String),
    Closed,
    Timeout,
}

fn ask(out: &mut dyn Write, lines: &Lines, prompt: &str) -> Answer {
    let _ = write!(out, "{prompt}");
    let _ = out.flush();
    match lines.next() {
        Ok(Some(line)) => Answer::Line(line),
        Ok(None) => Answer::Closed,
        Err(()) => Answer::Timeout,
    }
}

/// Parses an answer for an input; `Ok(None)` keeps the current value.
fn parse_input(node: &Node, answer: &str) -> Result<Option<Value>, String> {
    let answer = answer.trim();
    match node.component.as_str() {
        "TextField" | "DateTimeInput" => {
            Ok((!answer.is_empty()).then(|| Value::String(answer.to_owned())))
        }
        "CheckBox" => match answer.to_lowercase().as_str() {
            "" => Ok(None),
            "y" | "yes" | "x" | "1" | "true" => Ok(Some(Value::Bool(true))),
            "n" | "no" | "0" | "false" => Ok(Some(Value::Bool(false))),
            _ => Err("answer y or n".into()),
        },
        "Slider" => {
            if answer.is_empty() {
                return Ok(None);
            }
            let min = node.props.get("min").and_then(Value::as_f64).unwrap_or(0.0);
            let max = node
                .props
                .get("max")
                .and_then(Value::as_f64)
                .unwrap_or(100.0);
            let v: f64 = answer.parse().map_err(|_| "enter a number".to_owned())?;
            if v < min || v > max {
                return Err(format!("enter a number from {min} to {max}"));
            }
            if v.fract() == 0.0 && v.abs() < 9e15 {
                return Ok(Some(Value::from(v as i64)));
            }
            Ok(serde_json::Number::from_f64(v).map(Value::Number))
        }
        "ChoicePicker" => {
            if answer.is_empty() {
                return Ok(None);
            }
            let options: Vec<String> = node
                .props
                .get("options")
                .and_then(Value::as_array)
                .map(|o| {
                    o.iter()
                        .filter_map(|o| o.get("value")?.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let multiple = prop(node, "variant") == "multipleSelection";
            let mut chosen = Vec::new();
            for part in answer.split([',', ' ']).filter(|p| !p.is_empty()) {
                let index: usize = part
                    .parse()
                    .map_err(|_| "enter option numbers".to_owned())?;
                let value = options
                    .get(index.wrapping_sub(1))
                    .ok_or_else(|| format!("no option {index}"))?;
                chosen.push(Value::String(value.clone()));
            }
            if !multiple && chosen.len() > 1 {
                return Err("choose one option".into());
            }
            Ok(Some(Value::Array(chosen)))
        }
        _ => Ok(None),
    }
}

fn input_prompt(node: &Node, color: bool) -> String {
    let r = &Render {
        lines: Vec::new(),
        inputs: Vec::new(),
        buttons: Vec::new(),
        color,
    };
    let label = match prop(node, "label") {
        "" => node.id.as_str(),
        l => l,
    };
    let current = input_value_text(node);
    let hint = match node.component.as_str() {
        "CheckBox" => " (y/n)".to_owned(),
        "Slider" => format!(
            " ({}–{})",
            node.props.get("min").and_then(Value::as_f64).unwrap_or(0.0),
            node.props
                .get("max")
                .and_then(Value::as_f64)
                .unwrap_or(100.0)
        ),
        "DateTimeInput" => " (ISO 8601)".to_owned(),
        _ => String::new(),
    };
    let mut text = String::new();
    if node.component == "ChoicePicker" {
        let options = node
            .props
            .get("options")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for (i, o) in options.iter().enumerate() {
            let label = o
                .get("label")
                .and_then(Value::as_str)
                .or_else(|| o.get("value")?.as_str())
                .unwrap_or("");
            text.push_str(&format!("  {}) {label}\n", i + 1));
        }
        let many = prop(node, "variant") == "multipleSelection";
        text.push_str(&format!(
            "{}{}",
            r.style("1", label),
            if many {
                " (numbers, comma-separated)"
            } else {
                " (number)"
            }
        ));
    } else {
        text.push_str(&format!("{}{hint}", r.style("1", label)));
    }
    if !current.is_empty() {
        text.push_str(&format!(" [{current}]"));
    }
    text.push_str(": ");
    text
}

fn fresh(session: &Session, color: bool) -> Result<(Node, Render), String> {
    let tree = session.tree().map_err(|e| e.to_string())?;
    let mut r = Render {
        lines: Vec::new(),
        inputs: Vec::new(),
        buttons: Vec::new(),
        color,
    };
    render(&tree, &mut r);
    Ok((tree, r))
}

/// Shows `session` as text on `output`, reads answers from `input`, and
/// returns what the user chose. End of input closes (`closed: true`).
pub fn show_terminal(
    mut session: Session,
    input: Box<dyn BufRead + Send>,
    output: &mut dyn Write,
    options: &TerminalOptions,
) -> Result<Outcome, String> {
    let surface = session.surface().to_owned();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in input.lines() {
            let Ok(line) = line else { break };
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let lines = Lines {
        rx,
        deadline: options.timeout.map(|t| Instant::now() + t),
    };
    let io = |e: std::io::Error| e.to_string();
    if let Some(protocol) = options.image {
        let tree = session.tree().map_err(|e| e.to_string())?;
        let (canvas, _) = crate::render(&tree, &crate::HeadlessOptions::default());
        let png = crate::headless::encode_png(&canvas);
        write!(output, "{}", inline_image(&png, protocol)).map_err(io)?;
    }
    let (_, r) = fresh(&session, options.color)?;
    for line in &r.lines {
        writeln!(output, "{}", line.trim_end()).map_err(io)?;
    }
    let mut inputs = r.inputs;
    'form: loop {
        // Inputs, in order; each prompt shows the current value.
        for node in &inputs {
            let path = node.bindings.get("value").cloned();
            loop {
                let prompt = input_prompt(node, options.color);
                let answer = match ask(output, &lines, &prompt) {
                    Answer::Line(a) => a,
                    Answer::Closed => return Ok(Outcome::closed(&surface)),
                    Answer::Timeout => return Ok(Outcome::timed_out(&surface)),
                };
                match parse_input(node, &answer) {
                    Ok(Some(value)) => {
                        if let Some(path) = &path {
                            session.write(path, value).map_err(|e| e.to_string())?;
                        }
                        break;
                    }
                    Ok(None) => break,
                    Err(problem) => writeln!(output, "  {problem}").map_err(io)?,
                }
            }
        }
        // The buttons, re-resolved after the inputs (checks may have changed).
        loop {
            let (_, r) = fresh(&session, options.color)?;
            if r.buttons.is_empty() {
                return Ok(match ask(output, &lines, "Press Enter to close: ") {
                    Answer::Timeout => Outcome::timed_out(&surface),
                    _ => Outcome::closed(&surface),
                });
            }
            let default = r
                .buttons
                .iter()
                .position(|b| prop(b, "variant") == "primary" && !b.has_check_errors());
            let labels: Vec<String> = r
                .buttons
                .iter()
                .enumerate()
                .map(|(i, b)| format!("{}) {}", i + 1, button_label(b)))
                .collect();
            let mut prompt = format!("Choose {} ", labels.join("  "));
            if let Some(d) = default {
                prompt.push_str(&format!("[Enter: {}] ", button_label(&r.buttons[d])));
            }
            prompt.push_str("(q: close): ");
            let answer = match ask(output, &lines, &prompt) {
                Answer::Line(a) => a.trim().to_owned(),
                Answer::Closed => return Ok(Outcome::closed(&surface)),
                Answer::Timeout => return Ok(Outcome::timed_out(&surface)),
            };
            if answer.eq_ignore_ascii_case("q") {
                return Ok(Outcome::closed(&surface));
            }
            let index = if answer.is_empty() {
                default
            } else {
                answer.parse::<usize>().ok().and_then(|n| n.checked_sub(1))
            };
            let Some(button) = index.and_then(|i| r.buttons.get(i)) else {
                writeln!(output, "  enter a number from 1 to {}", r.buttons.len()).map_err(io)?;
                continue;
            };
            if button.has_check_errors() {
                for failure in &button.check_failures {
                    writeln!(output, "  {}", failure.message).map_err(io)?;
                }
                if r.inputs.is_empty() {
                    continue;
                }
                writeln!(output, "  (answer the fields again; Enter keeps a value)").map_err(io)?;
                inputs = r.inputs;
                continue 'form;
            }
            let activation = Activation {
                component_id: button.id.clone(),
                scope: button.scope.clone(),
            };
            if let Some(outcome) = session.activate(&activation) {
                writeln!(output).map_err(io)?;
                return Ok(outcome);
            }
        }
    }
}
