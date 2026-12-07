//! A native window (eframe, OpenGL) that shows a session until the user
//! acts, closes it, or the timeout passes. A live window ([`Live`]) also
//! applies messages that arrive while it is open.

use crate::{Outcome, Session};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

static PROCESS_START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// Records the process start time; call first thing in `main` so that
/// `EKRAN_MEASURE_FIRST_FRAME=1` reports time from start to first frame.
pub fn mark_process_start() {
    let _ = PROCESS_START.set(Instant::now());
}

/// Options for [`show_window`].
#[derive(Debug, Clone)]
pub struct WindowOptions {
    /// Window title.
    pub title: String,
    /// Inner size in points.
    pub size: [f32; 2],
    /// Give up after this long without an action.
    pub timeout: Option<Duration>,
    /// Set from another thread to close the window (MCP `close`); the
    /// window checks it at least every 100 ms.
    pub close: Option<Arc<AtomicBool>>,
    /// Where Image assets may load from (data URIs only by default).
    pub assets: Arc<ekran_core::AssetPolicy>,
}

impl Default for WindowOptions {
    fn default() -> Self {
        Self {
            title: "Ekran".into(),
            size: [520.0, 640.0],
            timeout: None,
            close: None,
            assets: Arc::default(),
        }
    }
}

/// A batch of A2UI messages for an open window, and where to send whether
/// they applied.
pub type LiveUpdate = (Vec<Value>, mpsc::Sender<Result<(), String>>);

/// Channels of a live window.
#[derive(Debug)]
pub struct Live {
    /// Message batches to apply while the window is open (checked at least
    /// every 100 ms).
    pub updates: mpsc::Receiver<LiveUpdate>,
    /// When set, each user action goes here and the window stays open; it
    /// ends only when closed (by the user or [`WindowOptions::close`]) or
    /// at the timeout. When `None`, the first action ends the window.
    pub actions: Option<mpsc::Sender<Outcome>>,
}

/// Shows `session` in a window and blocks until it ends. Must run on the
/// main thread (a macOS requirement).
pub fn show_window(session: Session, options: &WindowOptions) -> Result<Outcome, String> {
    show(session, options, None)
}

/// Like [`show_window`], and applies the updates `live` receives.
pub fn show_window_live(
    session: Session,
    options: &WindowOptions,
    live: Live,
) -> Result<Outcome, String> {
    show(session, options, Some(live))
}

fn show(session: Session, options: &WindowOptions, live: Option<Live>) -> Result<Outcome, String> {
    let surface = session.surface().to_owned();
    let result: Rc<RefCell<Option<Outcome>>> = Rc::new(RefCell::new(None));
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(&options.title)
            .with_inner_size(options.size)
            .with_active(true),
        centered: true,
        ..Default::default()
    };
    let deadline = options.timeout.map(|t| Instant::now() + t);
    let close = options.close.clone();
    let mut session = session;
    let mut first = true;
    let measure = std::env::var_os("EKRAN_MEASURE_FIRST_FRAME").is_some_and(|v| v == "1");
    let mut frames = 0u32;
    let sink = Rc::clone(&result);
    let options_title = options.title.clone();
    let assets = options.assets.clone();
    // winit panics (instead of failing) when a system library such as
    // libxkbcommon-x11 is missing; report that as an error.
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        eframe::run_ui_native(&options_title, native, move |ui, _frame| {
            let ctx = ui.ctx().clone();
            if first {
                first = false;
                crate::set_asset_policy(&ctx, assets.clone());
                crate::fonts::install(&ctx);
                ctx.request_repaint();
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            let mut done = None;
            frames += 1;
            // The first frame is on screen once the second update starts.
            if measure && frames == 2 {
                let start = PROCESS_START.get().copied().unwrap_or_else(Instant::now);
                eprintln!(
                    "{{\"first_frame_ms\":{:.1}}}",
                    start.elapsed().as_secs_f64() * 1000.0
                );
                done = Some(Outcome::closed(session.surface()));
            }
            if measure && frames == 1 {
                ctx.request_repaint();
            }
            let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
            if let Some(close) = &close {
                if close.swap(false, Ordering::SeqCst) {
                    done = Some(Outcome::closed(session.surface()));
                }
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            if let Some(live) = &live {
                while let Ok((messages, reply)) = live.updates.try_recv() {
                    let applied = session.apply(&messages).map_err(|e| e.to_string());
                    let _ = reply.send(applied);
                }
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            if let Some(deadline) = deadline {
                let now = Instant::now();
                if now >= deadline {
                    done = done.or_else(|| Some(Outcome::timed_out(session.surface())));
                } else {
                    ctx.request_repaint_after(deadline - now);
                }
            }
            let acted = egui::ScrollArea::vertical()
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(16)
                        .show(ui, |ui| session.ui(ui))
                        .inner
                })
                .inner;
            // Escape closes an open Modal first, the window otherwise.
            if escape && !acted.0.modal_open {
                done = done.or_else(|| Some(Outcome::closed(session.surface())));
            }
            match (acted.1, live.as_ref().and_then(|l| l.actions.as_ref())) {
                // A live window with an action channel stays open.
                (Some(action), Some(actions)) => {
                    let _ = actions.send(action);
                }
                (action, _) => done = done.or(action),
            }
            if let Some(outcome) = done {
                if sink.borrow().is_none() {
                    *sink.borrow_mut() = Some(outcome);
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        })
    }));
    match run {
        Ok(result) => result
            .map_err(|e| format!("window: {e} (no display? --screenshot renders without one)"))?,
        Err(panic) => {
            let text = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_else(|| "unknown panic".into());
            return Err(format!("window: {text}"));
        }
    }
    let outcome = result.borrow_mut().take();
    Ok(outcome.unwrap_or_else(|| Outcome::closed(&surface)))
}
