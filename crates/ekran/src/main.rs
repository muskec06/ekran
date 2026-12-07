//! `ekran` command line. Results go to stdout as one JSON line; logs go to
//! stderr. Exit codes: 0 action (or screenshot written), 1 error, 2 closed
//! without an action, 3 timeout.

mod mcp;

use ekran_core::AssetPolicy;
use ekran_egui::{
    parse_payload, screenshot, show_terminal, show_window, show_window_live, HeadlessOptions, Live,
    LiveUpdate, Session, TerminalOptions, Theme, WindowOptions,
};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, IsTerminal, Read, Write};
use std::process::ExitCode;
use std::sync::{mpsc, Arc};
use std::time::Duration;

const USAGE: &str = "\
usage: ekran show <file.json|-> [options]
       ekran mcp [--allow-dir <dir>]...   (MCP server on stdin/stdout)
       ekran to-express <file.json>      (print a payload as A2UI Express;
                                          `express` build feature)
       ekran --version

Shows A2UI v1.0 messages in a native window and prints what the user did
as one JSON line: {\"surface\", \"action\", \"context\", \"closed\", \"timeout\"}.

options:
  --screenshot <out.png>  render headless to a PNG and exit (no display needed)
  --timeout <seconds>     give up after this long (exit 3)
  --title <text>          window title (default: Ekran)
  --size <WxH>            window size in points (default: 520x640);
                          with --screenshot, W is the image width in points
  --theme <light|dark>    theme for --screenshot (default: light)
  --surface <id>          surface to show (default: the first one created)
  --express               the input is A2UI Express, not JSON (needs the
                          `express` build feature)
  --follow                with -: read JSON Lines from stdin and apply each
                          message as it arrives (live updates)
  --terminal              ask in the terminal instead of a window (also used
                          when no display is found)
  --allow-dir <dir>       Image files may load from inside <dir> (repeatable);
                          data: URIs always load, network URLs never do

exit codes: 0 action or screenshot, 1 error, 2 closed, 3 timeout";

#[derive(Debug, Default)]
struct ShowArgs {
    input: String,
    screenshot: Option<String>,
    timeout: Option<f64>,
    title: Option<String>,
    size: Option<[f32; 2]>,
    theme: Theme,
    surface: Option<String>,
    assets: AssetPolicy,
    follow: bool,
    express: bool,
    terminal: bool,
}

struct Failure {
    code: &'static str,
    message: String,
}

fn fail(code: &'static str, message: impl Into<String>) -> Failure {
    Failure {
        code,
        message: message.into(),
    }
}

fn parse_size(text: &str) -> Option<[f32; 2]> {
    let (w, h) = text.split_once(['x', 'X'])?;
    let size = [w.trim().parse().ok()?, h.trim().parse().ok()?];
    (size[0] >= 64.0 && size[1] >= 64.0 && size[0] <= 8192.0 && size[1] <= 8192.0).then_some(size)
}

fn parse_show(args: &[String]) -> Result<ShowArgs, Failure> {
    let mut out = ShowArgs::default();
    let mut input = None;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .cloned()
                .ok_or_else(|| fail("USAGE", format!("{name} needs a value")))
        };
        match arg.as_str() {
            "--screenshot" => out.screenshot = Some(value(arg)?),
            "--timeout" => {
                let v = value(arg)?;
                let secs: f64 = v
                    .parse()
                    .ok()
                    .filter(|s: &f64| s.is_finite() && *s > 0.0)
                    .ok_or_else(|| fail("USAGE", format!("bad --timeout {v:?}")))?;
                out.timeout = Some(secs);
            }
            "--title" => out.title = Some(value(arg)?),
            "--size" => {
                let v = value(arg)?;
                out.size =
                    Some(parse_size(&v).ok_or_else(|| fail("USAGE", format!("bad --size {v:?}")))?);
            }
            "--theme" => {
                out.theme = match value(arg)?.as_str() {
                    "light" => Theme::Light,
                    "dark" => Theme::Dark,
                    other => return Err(fail("USAGE", format!("bad --theme {other:?}"))),
                }
            }
            "--surface" => out.surface = Some(value(arg)?),
            "--follow" => out.follow = true,
            "--express" => out.express = true,
            "--terminal" => out.terminal = true,
            "--allow-dir" => {
                out.assets = std::mem::take(&mut out.assets)
                    .allow_dir(value(arg)?)
                    .map_err(|e| fail("USAGE", e))?;
            }
            flag if flag.starts_with("--") => {
                return Err(fail("USAGE", format!("unknown option {flag}")))
            }
            path if input.is_none() => input = Some(path.to_owned()),
            extra => return Err(fail("USAGE", format!("unexpected argument {extra:?}"))),
        }
    }
    out.input = input.ok_or_else(|| fail("USAGE", "missing input file (or - for stdin)"))?;
    if out.follow && out.express {
        return Err(fail(
            "USAGE",
            "--follow reads JSON Lines; it does not take --express",
        ));
    }
    if out.follow && (out.input != "-" || out.screenshot.is_some()) {
        return Err(fail("USAGE", "--follow reads stdin (-) and opens a window"));
    }
    if out.terminal && (out.follow || out.screenshot.is_some()) {
        return Err(fail(
            "USAGE",
            "--terminal does not take --follow or --screenshot",
        ));
    }
    Ok(out)
}

/// `ekran mcp` options: the asset policy is a server setting, chosen by
/// whoever configures the server, never by a payload.
fn parse_mcp(args: &[String]) -> Result<AssetPolicy, Failure> {
    let mut assets = AssetPolicy::new();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--allow-dir" => {
                let dir = it
                    .next()
                    .ok_or_else(|| fail("USAGE", "--allow-dir needs a value"))?;
                assets = assets.allow_dir(dir).map_err(|e| fail("USAGE", e))?;
            }
            other => return Err(fail("USAGE", format!("unexpected argument {other:?}"))),
        }
    }
    Ok(assets)
}

fn read_input(path: &str) -> Result<String, Failure> {
    let mut text = String::new();
    if path == "-" {
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| fail("IO_ERROR", format!("stdin: {e}")))?;
    } else {
        text =
            std::fs::read_to_string(path).map_err(|e| fail("IO_ERROR", format!("{path}: {e}")))?;
    }
    Ok(text)
}

fn runtime_failure(e: ekran_core::RuntimeError) -> Failure {
    Failure {
        code: "PAYLOAD_ERROR",
        message: e.to_string(),
    }
}

/// `--follow`: reads JSON Lines from stdin until a surface exists, then
/// shows it while a thread applies the remaining lines as they arrive.
fn follow(args: &ShowArgs, options: &WindowOptions) -> Result<(Value, u8), Failure> {
    let mut lines = std::io::BufReader::new(std::io::stdin()).lines();
    let mut messages = Vec::new();
    let session = loop {
        let Some(line) = lines.next() else {
            return Err(fail(
                "PAYLOAD_ERROR",
                "stdin ended before a surface was created",
            ));
        };
        let line = line.map_err(|e| fail("IO_ERROR", format!("stdin: {e}")))?;
        if line.trim().is_empty() {
            continue;
        }
        messages.extend(parse_payload(&line).map_err(runtime_failure)?);
        let creates = messages.iter().any(|m| m.get("createSurface").is_some());
        let has_root = messages.iter().any(|m| {
            m["updateComponents"]["components"]
                .as_array()
                .is_some_and(|c| c.iter().any(|c| c["id"] == "root"))
        });
        if creates && has_root {
            break Session::new(&messages, args.surface.as_deref()).map_err(runtime_failure)?;
        }
    };
    let (updates, updates_rx) = mpsc::channel::<LiveUpdate>();
    std::thread::spawn(move || {
        for line in lines {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            let batch = match parse_payload(&line) {
                Ok(batch) => batch,
                Err(e) => {
                    eprintln!("ekran: line ignored: {e}");
                    continue;
                }
            };
            let (reply, applied) = mpsc::channel();
            if updates.send((batch, reply)).is_err() {
                break;
            }
            if let Ok(Err(e)) = applied.recv() {
                eprintln!("ekran: update failed: {e}");
            }
        }
    });
    let live = Live {
        updates: updates_rx,
        actions: None,
    };
    let outcome = show_window_live(session, options, live).map_err(|e| fail("WINDOW_ERROR", e))?;
    Ok((outcome.to_json(), outcome.exit_code() as u8))
}

/// Compiles A2UI Express input to messages.
#[cfg(feature = "express")]
fn express(text: &str) -> Result<Vec<Value>, Failure> {
    ekran_core::express::compile_express(text).map_err(runtime_failure)
}

#[cfg(not(feature = "express"))]
fn express(_text: &str) -> Result<Vec<Value>, Failure> {
    Err(fail(
        "USAGE",
        "this ekran was built without the `express` feature",
    ))
}

/// `to-express`: prints a JSON payload as Express.
fn to_express(args: &[String]) -> Result<(Value, u8), Failure> {
    let [path] = args else {
        return Err(fail("USAGE", "to-express takes one file (or -)"));
    };
    let messages = parse_payload(&read_input(path)?).map_err(runtime_failure)?;
    #[cfg(feature = "express")]
    {
        let text = ekran_core::express::to_express(&messages).map_err(runtime_failure)?;
        Ok((json!({"express": text}), 0))
    }
    #[cfg(not(feature = "express"))]
    {
        let _ = messages;
        Err(fail(
            "USAGE",
            "this ekran was built without the `express` feature",
        ))
    }
}

/// Runs `show`; returns the JSON result and the exit code.
fn show(args: &ShowArgs) -> Result<(Value, u8), Failure> {
    if args.follow {
        if !ekran_egui::display_available() {
            return Err(fail(
                "NO_DISPLAY",
                "no display found; --follow needs a window",
            ));
        }
        return follow(args, &window_options(args));
    }
    let text = read_input(&args.input)?;
    let messages = if args.express {
        express(&text)?
    } else {
        parse_payload(&text).map_err(runtime_failure)?
    };
    let warnings = ekran_core::hints::warnings(&messages);
    for warning in &warnings {
        eprintln!("ekran: warning: {warning}");
    }
    let (mut value, code) = show_messages(args, &messages)?;
    if !warnings.is_empty() {
        value["warnings"] = json!(warnings);
    }
    Ok((value, code))
}

/// `show` once the payload is read: screenshot, terminal or window.
fn show_messages(args: &ShowArgs, messages: &[Value]) -> Result<(Value, u8), Failure> {
    let messages = messages.to_vec();
    if let Some(path) = &args.screenshot {
        let options = HeadlessOptions {
            width: args.size.map_or(480.0, |s| s[0]),
            pixels_per_point: 2.0,
            theme: args.theme,
            assets: Arc::new(args.assets.clone()),
        };
        let shot =
            screenshot(&messages, args.surface.as_deref(), &options).map_err(runtime_failure)?;
        std::fs::write(path, &shot.png).map_err(|e| fail("IO_ERROR", format!("{path}: {e}")))?;
        return Ok((shot.summary(Some(path)), 0));
    }
    let session = Session::new(&messages, args.surface.as_deref()).map_err(runtime_failure)?;
    if args.terminal || !ekran_egui::display_available() {
        return terminal(session, args);
    }
    let outcome = match show_window(session, &window_options(args)) {
        Ok(outcome) => outcome,
        Err(e) if terminal_io(&args.input).is_some() => {
            eprintln!("ekran: no window ({e}); asking in the terminal");
            let session =
                Session::new(&messages, args.surface.as_deref()).map_err(runtime_failure)?;
            return terminal(session, args);
        }
        Err(e) => return Err(fail("WINDOW_ERROR", e)),
    };
    Ok((outcome.to_json(), outcome.exit_code() as u8))
}

type TerminalIo = (Box<dyn BufRead + Send>, Box<dyn Write>, bool);

/// Where the terminal fallback talks: the controlling terminal, or else
/// stdin (when the payload did not come from it) and stderr. stdout stays
/// for the JSON result. The flag says whether output is a terminal.
fn terminal_io(input: &str) -> Option<TerminalIo> {
    #[cfg(unix)]
    let tty = ("/dev/tty", "/dev/tty");
    #[cfg(windows)]
    let tty = ("CONIN$", "CONOUT$");
    #[cfg(any(unix, windows))]
    {
        let read = std::fs::File::open(tty.0);
        let write = std::fs::OpenOptions::new().write(true).open(tty.1);
        if let (Ok(read), Ok(write)) = (read, write) {
            return Some((Box::new(BufReader::new(read)), Box::new(write), true));
        }
    }
    if input == "-" {
        return None;
    }
    let tty = std::io::stderr().is_terminal();
    Some((
        Box::new(BufReader::new(std::io::stdin())),
        Box::new(std::io::stderr()),
        tty,
    ))
}

/// Shows `session` in the terminal (D-027).
fn terminal(session: Session, args: &ShowArgs) -> Result<(Value, u8), Failure> {
    let Some((input, mut output, tty)) = terminal_io(&args.input) else {
        return Err(fail(
            "NO_DISPLAY",
            "no display and no terminal to ask in (the payload came on stdin); \
             pass a file, or use --screenshot",
        ));
    };
    let options = TerminalOptions {
        color: tty && std::env::var_os("NO_COLOR").is_none(),
        image: tty
            .then(ekran_egui::terminal::detect_image_protocol)
            .flatten(),
        timeout: args.timeout.map(Duration::from_secs_f64),
    };
    let outcome = show_terminal(session, input, &mut output, &options)
        .map_err(|e| fail("TERMINAL_ERROR", e))?;
    Ok((outcome.to_json(), outcome.exit_code() as u8))
}

fn window_options(args: &ShowArgs) -> WindowOptions {
    let mut options = WindowOptions::default();
    if let Some(title) = &args.title {
        options.title.clone_from(title);
    }
    if let Some(size) = args.size {
        options.size = size;
    }
    options.timeout = args.timeout.map(Duration::from_secs_f64);
    options.assets = Arc::new(args.assets.clone());
    options
}

fn main() -> ExitCode {
    ekran_egui::mark_process_start();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("--version" | "-V" | "version") => {
            println!("ekran {}", ekran_core::VERSION);
            return ExitCode::SUCCESS;
        }
        Some("--help" | "-h" | "help") => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Some("show") => parse_show(&args[1..]).and_then(|a| show(&a)),
        Some("to-express") => to_express(&args[1..]),
        Some("mcp") => match parse_mcp(&args[1..]) {
            Ok(assets) => {
                mcp::serve(Arc::new(assets));
                return ExitCode::SUCCESS;
            }
            Err(failure) => Err(failure),
        },
        Some(other) => Err(fail("USAGE", format!("unknown command {other:?}"))),
        None => Err(fail("USAGE", "missing command")),
    };
    match result {
        Ok((value, code)) => {
            println!("{value}");
            ExitCode::from(code)
        }
        Err(failure) => {
            eprintln!("ekran: {}", failure.message);
            if failure.code == "USAGE" {
                eprintln!("{USAGE}");
            }
            let mut error = json!({"code": failure.code, "message": failure.message});
            if let Some(hint) = ekran_core::hints::hint(&failure.message) {
                eprintln!("ekran: hint: {hint}");
                error["hint"] = json!(hint);
            }
            println!("{}", json!({ "error": error }));
            ExitCode::from(1)
        }
    }
}
