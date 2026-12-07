//! Terminal fallback: the surface as text, answers from a reader, the same
//! outcome as a window.

use ekran_egui::{parse_payload, show_terminal, Outcome, Session, TerminalOptions};
use serde_json::{json, Value};
use std::time::Duration;

fn load(path: &str) -> Vec<Value> {
    let full = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    parse_payload(&std::fs::read_to_string(full).unwrap()).unwrap()
}

fn run(path: &str, answers: &str, options: TerminalOptions) -> (Outcome, String) {
    let session = Session::new(&load(path), None).unwrap();
    let input = Box::new(std::io::Cursor::new(answers.as_bytes().to_vec()));
    let mut output = Vec::new();
    let outcome = show_terminal(session, input, &mut output, &options).unwrap();
    (outcome, String::from_utf8(output).unwrap())
}

const APPROVE: &str = "../../examples/approve.json";

#[test]
fn approve_with_enter_takes_the_primary_button() {
    let (outcome, text) = run(APPROVE, "\n", TerminalOptions::default());
    assert!(text.contains("Run database migration?"), "{text}");
    assert!(text.contains("billing (production)"), "{text}");
    assert!(text.contains("[1] Reject"), "{text}");
    assert!(text.contains("[Enter: Approve]"), "{text}");
    assert!(!text.contains('\x1b'), "no ANSI without color");
    assert_eq!(outcome.action.as_deref(), Some("approve"));
    assert_eq!(
        outcome.context,
        json!({"migration": "2026_12_07_add_invoice_index", "database": "billing (production)"})
    );
}

#[test]
fn approve_by_number_and_close() {
    let (outcome, _) = run(APPROVE, "1\n", TerminalOptions::default());
    assert_eq!(outcome.action.as_deref(), Some("reject"));
    let (outcome, text) = run(APPROVE, "7\nq\n", TerminalOptions::default());
    assert!(outcome.closed && outcome.action.is_none());
    assert!(text.contains("enter a number from 1 to 2"), "{text}");
    let (outcome, _) = run(APPROVE, "", TerminalOptions::default());
    assert!(outcome.closed, "end of input closes");
}

#[cfg(unix)]
#[test]
fn approve_times_out() {
    let session = Session::new(&load(APPROVE), None).unwrap();
    let (_keep, reader) = std::os::unix::net::UnixStream::pair().unwrap();
    let input = Box::new(std::io::BufReader::new(reader));
    let options = TerminalOptions {
        timeout: Some(Duration::from_millis(100)),
        ..Default::default()
    };
    let outcome = show_terminal(session, input, &mut Vec::new(), &options).unwrap();
    assert!(outcome.timeout);
}

#[test]
fn order_form_asks_for_each_input() {
    // First pass leaves the required name empty: the submit is refused and
    // the fields are asked again; Enter keeps a value.
    let answers = "\n\n\n\n\n\n1\nAda\n2\n1,2\n2\ny\n\n\n";
    let (outcome, text) = run(
        "tests/fixtures/order-form.json",
        answers,
        TerminalOptions::default(),
    );
    assert!(text.contains("(disabled)"), "{text}");
    assert!(text.contains("answer the fields again"), "{text}");
    assert_eq!(outcome.action.as_deref(), Some("placeOrder"), "{text}");
    assert_eq!(
        outcome.context,
        json!({
            "name": "Ada",
            "size": ["l"],
            "extras": ["milk", "sugar"],
            "cups": 2,
            "gift": true,
            "time": "08:30",
        })
    );
}

#[test]
fn bad_answers_are_asked_again() {
    let answers = "Ada\n9\n2\n\nlots\n3\nmaybe\nn\n\n\n";
    let (outcome, text) = run(
        "tests/fixtures/order-form.json",
        answers,
        TerminalOptions::default(),
    );
    assert!(text.contains("no option 9"), "{text}");
    assert!(text.contains("enter a number"), "{text}");
    assert!(text.contains("answer y or n"), "{text}");
    assert_eq!(outcome.context["cups"], json!(3), "{text}");
    assert_eq!(outcome.context["gift"], json!(false));
}

#[test]
fn color_and_inline_image() {
    let options = TerminalOptions {
        color: true,
        image: Some(ekran_egui::terminal::ImageProtocol::Kitty),
        timeout: None,
    };
    let (outcome, text) = run(APPROVE, "\n", options);
    assert!(text.starts_with("\x1b_Gf=100,a=T"), "kitty image first");
    assert!(text.contains("\x1b[1m"), "bold heading");
    assert_eq!(outcome.action.as_deref(), Some("approve"));
    let iterm =
        ekran_egui::terminal::inline_image(b"png", ekran_egui::terminal::ImageProtocol::Iterm2);
    assert!(iterm.starts_with("\x1b]1337;File=inline=1;size=3"));
}
