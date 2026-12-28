//! Help > Report a Bug. A test binary of its own: the page is one switch for the whole process.

use deckcraft_engine::Session;
use deckcraft_ui_egui::{Services, SlideApp, UI_COMMANDS};
use serde_json::json;

#[test]
fn the_command_opens_report_a_bug() {
    assert!(UI_COMMANDS.iter().any(|c| c.0 == "app.reportBug" && c.1 == "Report a Bug"));
    let mut app = SlideApp::new(Session::with_new(), Services::default());
    assert!(app.run("app.reportBug", json!({})).is_ok());
    assert!(craft_publik::report::is_open());
}
