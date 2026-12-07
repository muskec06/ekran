//! `ekran mcp`: a Model Context Protocol server on stdin/stdout
//! (newline-delimited JSON-RPC 2.0). Tools: `show`, `open`, `update`,
//! `wait`, `screenshot`, `close`.
//!
//! Windows must open on the main thread (macOS; eframe also reuses one event
//! loop per thread), so the main thread only runs windows (`show`, `open`).
//! A reader thread parses stdin and answers everything else, so an agent can
//! update, wait on or close a window while it is open; `update` and `wait`
//! run on their own threads because they wait for the window.

use ekran_core::{base64, AssetPolicy};
use ekran_egui::{
    parse_payload, screenshot, show_window, show_window_live, HeadlessOptions, Live, LiveUpdate,
    Outcome, Session, Theme, WindowOptions,
};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Protocol versions this server speaks (the tool features used are the
/// same in all of them).
const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const INSTRUCTIONS: &str = "Ekran shows A2UI v1.0 user interfaces in a native window on the \
user's screen. Use `show` when you need the user to see something structured (a table, a \
summary card) or to decide (approve/reject, pick an option): it blocks until they click a \
button or close the window and returns the action and its context. Use `screenshot` to check \
how a payload renders without bothering the user. Use `close` to dismiss a window you opened. \
For something the user watches while you work (progress, status), use `open`, then `update` \
as things change and `wait` to read their clicks. \
Images load from data: URIs, or from files inside the directories the user allowed with \
--allow-dir; network URLs are never fetched. \
Payload rules: every message has \"version\": \"1.0\" (exactly). Bind data with \
{\"@path\": \"/field\"} (not {\"path\": ...} or \"${/field}\"). Text variants are only \
\"caption\" and \"body\"; write headings as markdown (\"## Title\", **bold**). Table, Code, \
Progress, Diff, Log, Tree and Chart need createSurface catalogId \
https://github.com/muskec06/ekran/catalogs/dev/v1/catalog.json, which also has every basic \
component. Errors end with a hint on how to fix the payload.";

/// Shared between the reader thread and the main thread.
struct Shared {
    out: Mutex<std::io::Stdout>,
    window_open: AtomicBool,
    close: Arc<AtomicBool>,
    version: OnceLock<String>,
    assets: Arc<AssetPolicy>,
    /// The window opened by the last `open` (kept after it closes, so a
    /// later `wait` reports closed).
    live: Mutex<Option<LiveHandle>>,
}

/// The agent's side of an `open` window.
#[derive(Clone)]
struct LiveHandle {
    surface: String,
    updates: mpsc::Sender<LiveUpdate>,
    actions: Arc<Mutex<mpsc::Receiver<Outcome>>>,
}

/// Work for the main thread: requests that open a window.
enum WindowJob {
    Show(Value),
    Open(Value, Live),
}

impl Shared {
    fn send(&self, value: &Value) {
        let mut out = self.out.lock().unwrap_or_else(|e| e.into_inner());
        // A closed stdout means the client is gone; nothing left to do.
        let _ = writeln!(out, "{value}").and_then(|()| out.flush());
    }

    fn structured(&self) -> bool {
        self.version
            .get()
            .is_some_and(|v| v.as_str() >= "2025-06-18")
    }
}

/// Runs the server until stdin closes.
pub fn serve(assets: Arc<AssetPolicy>) {
    let shared = Arc::new(Shared {
        out: Mutex::new(std::io::stdout()),
        window_open: AtomicBool::new(false),
        close: Arc::new(AtomicBool::new(false)),
        version: OnceLock::new(),
        assets,
        live: Mutex::new(None),
    });
    let (tx, rx) = mpsc::channel::<WindowJob>();
    let reader = Arc::clone(&shared);
    let reader_thread = std::thread::spawn(move || {
        let mut workers = Vec::new();
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            let request: Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(e) => {
                    reader.send(&error(Value::Null, -32700, &format!("parse error: {e}")));
                    continue;
                }
            };
            let tool = if request["method"] == "tools/call" {
                request["params"]["name"].as_str().unwrap_or_default()
            } else {
                ""
            };
            match tool {
                "show" | "open" => {
                    if reader.window_open.swap(true, Ordering::SeqCst) {
                        let busy = "a window is already open; `close` it or `wait` for it first";
                        reader.send(&reply(request["id"].clone(), tool_error(busy)));
                        continue;
                    }
                    reader.close.store(false, Ordering::SeqCst);
                    let job = if tool == "open" {
                        WindowJob::Open(request, reader.start_live())
                    } else {
                        WindowJob::Show(request)
                    };
                    if tx.send(job).is_err() {
                        break;
                    }
                }
                "update" | "wait" => {
                    let worker = Arc::clone(&reader);
                    workers.retain(|w: &std::thread::JoinHandle<()>| !w.is_finished());
                    workers.push(std::thread::spawn(move || {
                        if let Some(response) = handle(&worker, &request) {
                            worker.send(&response);
                        }
                    }));
                }
                _ => {
                    if let Some(response) = handle(&reader, &request) {
                        reader.send(&response);
                    }
                }
            }
        }
        // The client is gone: nobody can answer an open window any more.
        // Close it and let pending `update`/`wait` calls finish first.
        reader.close.store(true, Ordering::SeqCst);
        drop(tx);
        for worker in workers {
            let _ = worker.join();
        }
    });
    eprintln!("ekran mcp: ready (ekran {})", ekran_core::VERSION);
    for job in rx {
        match job {
            WindowJob::Show(request) => {
                let args = request["params"]["arguments"].clone();
                let result = tool_show(&shared, &args);
                shared.window_open.store(false, Ordering::SeqCst);
                shared.send(&reply(request["id"].clone(), result));
            }
            WindowJob::Open(request, live) => {
                tool_open(&shared, &request, live);
                shared.window_open.store(false, Ordering::SeqCst);
            }
        }
    }
    let _ = reader_thread.join();
}

impl Shared {
    /// Channels for a new live window; the agent's side replaces the last.
    fn start_live(&self) -> Live {
        let (updates, updates_rx) = mpsc::channel();
        let (actions_tx, actions) = mpsc::channel();
        *self.live.lock().unwrap_or_else(|e| e.into_inner()) = Some(LiveHandle {
            surface: String::new(),
            updates,
            actions: Arc::new(Mutex::new(actions)),
        });
        Live {
            updates: updates_rx,
            actions: Some(actions_tx),
        }
    }
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn reply(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

/// Handles one message; `None` for notifications.
fn handle(shared: &Shared, request: &Value) -> Option<Value> {
    let id = request.get("id").cloned();
    let method = request["method"].as_str().unwrap_or_default();
    let params = &request["params"];
    let Some(id) = id else {
        // Notifications (e.g. notifications/initialized) need no answer.
        return None;
    };
    Some(match method {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            let version = VERSIONS
                .iter()
                .find(|v| **v == asked)
                .copied()
                .unwrap_or(VERSIONS[0]);
            let _ = shared.version.set(version.to_owned());
            reply(
                id,
                json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "ekran", "version": ekran_core::VERSION},
                    "instructions": INSTRUCTIONS,
                }),
            )
        }
        "ping" => reply(id, json!({})),
        "tools/list" => reply(id, json!({"tools": tools()})),
        "tools/call" => {
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            match params["name"].as_str().unwrap_or_default() {
                "update" => reply(id, tool_update(shared, &args)),
                "wait" => reply(id, tool_wait(shared, &args)),
                "screenshot" => reply(id, tool_screenshot(shared, &args)),
                "close" => reply(id, tool_close(shared)),
                other => error(id, -32602, &format!("unknown tool {other:?}")),
            }
        }
        other => error(id, -32601, &format!("method not found: {other}")),
    })
}

fn messages_schema() -> Value {
    json!({
        "type": "array",
        "items": {"type": "object"},
        "description": "A2UI v1.0 messages, applied in order, each with \"version\": \"1.0\": \
    createSurface (catalogId https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json, or \
    the dev catalog https://github.com/muskec06/ekran/catalogs/dev/v1/catalog.json for Table, \
    Code, Progress, Diff, Log, Tree, Chart), updateComponents (one component has id \"root\"), \
    updateDataModel. Bind data with {\"@path\": \"/x\"}. Buttons with action.event return \
    the event name and its resolved context."
    })
}

fn tools() -> Value {
    let mut tools = json!([
        {
            "name": "show",
            "title": "Show UI and wait for the user",
            "description": "Show an A2UI v1.0 surface in a native window on the user's screen \
    and wait until they click a button with an event action, close the window, or the timeout \
    passes. Use it for approvals, choices and structured results the user should see. Returns \
    {surface, action, context, closed, timeout}: action is the clicked event's name, context its \
    resolved context. Blocks; give a timeout when the user may be away.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "messages": messages_schema(),
                    "title": {"type": "string", "description": "Window title (default: Ekran)."},
                    "timeout": {"type": "number", "description": "Seconds to wait before giving up (default: no limit)."},
                    "surface": {"type": "string", "description": "Surface to show (default: the first created)."}
                },
                "required": ["messages"]
            }
        },
        {
            "name": "open",
            "title": "Open a live UI",
            "description": "Open an A2UI v1.0 surface in a native window and return at once \
    with {surface, open}. Use it for something the user watches while you work (a progress or \
    status panel): change it with `update`, read the user's clicks with `wait`, dismiss it with \
    `close`. The window stays open after a click. One window at a time.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "messages": messages_schema(),
                    "title": {"type": "string", "description": "Window title (default: Ekran)."},
                    "surface": {"type": "string", "description": "Surface to show (default: the first created)."}
                },
                "required": ["messages"]
            }
        },
        {
            "name": "update",
            "title": "Update the live UI",
            "description": "Apply more A2UI v1.0 messages to the window `open` showed, e.g. \
    updateDataModel {surfaceId, path, value} to change one value, or updateComponents to change \
    parts of the layout. Returns {surface, applied} once the window has applied them.",
            "inputSchema": {
                "type": "object",
                "properties": {"messages": messages_schema()},
                "required": ["messages"]
            }
        },
        {
            "name": "wait",
            "title": "Wait for the user on the live UI",
            "description": "Wait for the next button click on the window `open` showed. \
    Returns {surface, action, context, closed, timeout}; clicks made before the call are \
    returned in order. closed: true once the user closed the window.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "timeout": {"type": "number", "description": "Seconds to wait (default: no limit). On timeout the window stays open."}
                }
            }
        },
        {
            "name": "screenshot",
            "title": "Render UI to an image",
            "description": "Render an A2UI v1.0 surface headless and return it as a PNG image, \
    without opening a window or interrupting the user. Use it to check a payload before `show`, \
    or to look at a result yourself. Also reports components drawn as placeholders (not yet \
    supported).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "messages": messages_schema(),
                    "width": {"type": "number", "description": "Image width in points (default 480; pixels are 2x)."},
                    "theme": {"type": "string", "enum": ["light", "dark"], "description": "Default: light."},
                    "surface": {"type": "string", "description": "Surface to render (default: the first created)."}
                },
                "required": ["messages"]
            }
        },
        {
            "name": "close",
            "title": "Close the open window",
            "description": "Close the window a running `show` call or `open` opened (that call, \
    or a pending `wait`, then returns closed: true). Use it when the question became moot. Returns {closed}: false when no \
    window was open.",
            "inputSchema": {"type": "object", "properties": {}}
        }
    ]);
    for tool in tools.as_array_mut().into_iter().flatten() {
        let properties = &mut tool["inputSchema"]["properties"];
        if properties["messages"].is_object() {
            format_schema(properties);
        }
    }
    tools
}

fn tool_error(message: &str) -> Value {
    json!({"content": [{"type": "text", "text": message}], "isError": true})
}

/// "invalid payload: …" plus a hint on how to fix it, when Ekran knows one.
fn payload_error(e: &dyn std::fmt::Display) -> String {
    let message = e.to_string();
    match ekran_core::hints::hint(&message) {
        Some(hint) => format!("invalid payload: {message}\nhint: {hint}"),
        None => format!("invalid payload: {message}"),
    }
}

/// Adds `warnings` (strings shown literally that look like bindings).
fn with_warnings(mut value: Value, messages: &[Value]) -> Value {
    let warnings = ekran_core::hints::warnings(messages);
    if !warnings.is_empty() {
        value["warnings"] = json!(warnings);
    }
    value
}

fn tool_ok(shared: &Shared, value: Value, mut content: Vec<Value>) -> Value {
    content.insert(0, json!({"type": "text", "text": value.to_string()}));
    let mut result = json!({"content": content, "isError": false});
    if shared.structured() {
        result["structuredContent"] = value;
    }
    result
}

/// Reads `messages`: an array, `{"messages": [...]}` or a JSON string of
/// either; with `format: "express"`, a string of A2UI Express.
fn messages(args: &Value) -> Result<Vec<Value>, String> {
    let text = match &args["messages"] {
        Value::Null => return Err("missing argument: messages".into()),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    match args["format"].as_str() {
        None | Some("json") => parse_payload(&text).map_err(|e| payload_error(&e)),
        #[cfg(feature = "express")]
        Some("express") => ekran_core::express::compile_express(&text)
            .map_err(|e| format!("messages (express): {e}")),
        Some(other) => Err(format!(
            "unknown format {other:?}; this server reads {}",
            if cfg!(feature = "express") {
                "json or express"
            } else {
                "json (built without express)"
            }
        )),
    }
}

/// The `format` tool argument, listed only when Express is built in.
fn format_schema(properties: &mut Value) {
    if cfg!(feature = "express") {
        properties["format"] = json!({
            "type": "string",
            "enum": ["json", "express"],
            "description": "json (default): messages is A2UI JSON. express: messages is one \
        A2UI Express block (a string), compiled to A2UI against the basic and dev catalogs."
        });
    }
}

/// `show`/`open` where no window can open. stdin/stdout carry the protocol,
/// so the CLI's terminal fallback is not possible here (D-027).
const NO_DISPLAY: &str = "no display: Ekran cannot open a window here (no DISPLAY or \
WAYLAND_DISPLAY). Use the `screenshot` tool to render the surface to a PNG, or run \
`ekran show <file> --terminal` in a terminal to ask the user there.";

fn tool_show(shared: &Shared, args: &Value) -> Value {
    let messages = match messages(args) {
        Ok(m) => m,
        Err(e) => return tool_error(&e),
    };
    let session = match Session::new(&messages, args["surface"].as_str()) {
        Ok(s) => s,
        Err(e) => return tool_error(&payload_error(&e)),
    };
    if !ekran_egui::display_available() {
        return tool_error(NO_DISPLAY);
    }
    let mut options = WindowOptions::default();
    if let Some(title) = args["title"].as_str() {
        options.title = title.to_owned();
    }
    if let Some(secs) = args["timeout"]
        .as_f64()
        .filter(|s| s.is_finite() && *s > 0.0)
    {
        options.timeout = Some(Duration::from_secs_f64(secs));
    }
    options.close = Some(Arc::clone(&shared.close));
    options.assets = Arc::clone(&shared.assets);
    match show_window(session, &options) {
        Ok(outcome) => tool_ok(
            shared,
            with_warnings(outcome.to_json(), &messages),
            Vec::new(),
        ),
        Err(e) => tool_error(&e),
    }
}

/// `open`: answers as soon as the window is about to open, then runs it
/// until it is closed; actions go to `wait`.
fn tool_open(shared: &Shared, request: &Value, live: Live) {
    let id = request["id"].clone();
    let args = &request["params"]["arguments"];
    let mut opened = json!({"open": true});
    let session = match messages(args).and_then(|m| {
        opened = with_warnings(json!({"open": true}), &m);
        let session = Session::new(&m, args["surface"].as_str()).map_err(|e| payload_error(&e))?;
        if !ekran_egui::display_available() {
            return Err(NO_DISPLAY.to_owned());
        }
        Ok(session)
    }) {
        Ok(s) => s,
        Err(e) => {
            // Free the slot before answering, so the next call is not busy.
            shared.window_open.store(false, Ordering::SeqCst);
            shared.send(&reply(id, tool_error(&e)));
            return;
        }
    };
    let surface = session.surface().to_owned();
    if let Some(handle) = shared
        .live
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()
    {
        handle.surface.clone_from(&surface);
    }
    let mut options = WindowOptions::default();
    if let Some(title) = args["title"].as_str() {
        options.title = title.to_owned();
    }
    options.close = Some(Arc::clone(&shared.close));
    options.assets = Arc::clone(&shared.assets);
    shared.send(&reply(
        id,
        tool_ok(
            shared,
            {
                opened["surface"] = json!(surface);
                opened
            },
            Vec::new(),
        ),
    ));
    let actions = live.actions.clone();
    let end = show_window_live(session, &options, live).unwrap_or_else(|e| {
        eprintln!("ekran mcp: {e}");
        Outcome::closed(&surface)
    });
    if let Some(actions) = actions {
        let _ = actions.send(end);
    }
}

/// The agent's side of the last `open` window.
fn live_handle(shared: &Shared) -> Result<LiveHandle, String> {
    let live = shared.live.lock().unwrap_or_else(|e| e.into_inner());
    live.clone()
        .ok_or_else(|| "no window was opened; call `open` first".to_owned())
}

/// `update`: applies messages to the open window.
fn tool_update(shared: &Shared, args: &Value) -> Value {
    let messages = match messages(args) {
        Ok(m) => m,
        Err(e) => return tool_error(&e),
    };
    let LiveHandle {
        updates, surface, ..
    } = match live_handle(shared) {
        Ok(h) => h,
        Err(e) => return tool_error(&e),
    };
    let count = messages.len();
    let done = with_warnings(json!({"surface": surface, "applied": count}), &messages);
    let (reply_tx, reply_rx) = mpsc::channel();
    if updates.send((messages, reply_tx)).is_err() {
        return tool_error("the window is closed; call `open` again");
    }
    match reply_rx.recv_timeout(Duration::from_secs(10)) {
        Ok(Ok(())) => tool_ok(shared, done, Vec::new()),
        Ok(Err(e)) => {
            tool_error(&payload_error(&e).replacen("invalid payload", "invalid update", 1))
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            tool_error("the window did not apply the update in 10 s")
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            tool_error("the window is closed; call `open` again")
        }
    }
}

/// `wait`: the next user action on the open window (or closed / timeout).
fn tool_wait(shared: &Shared, args: &Value) -> Value {
    let LiveHandle {
        actions, surface, ..
    } = match live_handle(shared) {
        Ok(h) => h,
        Err(e) => return tool_error(&e),
    };
    let timeout = args["timeout"]
        .as_f64()
        .filter(|s| s.is_finite() && *s > 0.0)
        .map(Duration::from_secs_f64);
    let actions = actions.lock().unwrap_or_else(|e| e.into_inner());
    let next = match timeout {
        Some(t) => actions.recv_timeout(t),
        None => actions
            .recv()
            .map_err(|_| mpsc::RecvTimeoutError::Disconnected),
    };
    let outcome = match next {
        Ok(outcome) => outcome,
        Err(mpsc::RecvTimeoutError::Timeout) => Outcome::timed_out(&surface),
        Err(mpsc::RecvTimeoutError::Disconnected) => Outcome::closed(&surface),
    };
    tool_ok(shared, outcome.to_json(), Vec::new())
}

fn tool_screenshot(shared: &Shared, args: &Value) -> Value {
    let messages = match messages(args) {
        Ok(m) => m,
        Err(e) => return tool_error(&e),
    };
    let width = args["width"]
        .as_f64()
        .filter(|w| (64.0..=4096.0).contains(w))
        .unwrap_or(480.0) as f32;
    let theme = match args["theme"].as_str() {
        Some("dark") => Theme::Dark,
        _ => Theme::Light,
    };
    let options = HeadlessOptions {
        width,
        pixels_per_point: 2.0,
        theme,
        assets: Arc::clone(&shared.assets),
    };
    match screenshot(&messages, args["surface"].as_str(), &options) {
        Ok(shot) => tool_ok(
            shared,
            with_warnings(shot.summary(None), &messages),
            vec![
                json!({"type": "image", "data": base64::encode(&shot.png), "mimeType": "image/png"}),
            ],
        ),
        Err(e) => tool_error(&payload_error(&e)),
    }
}

fn tool_close(shared: &Shared) -> Value {
    let open = shared.window_open.load(Ordering::SeqCst);
    if open {
        shared.close.store(true, Ordering::SeqCst);
    }
    tool_ok(shared, json!({"closed": open}), Vec::new())
}
