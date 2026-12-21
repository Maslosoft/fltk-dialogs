//! Run on a disposable X display. This test replaces the system clipboard.
#![cfg(target_os = "linux")]

use fltk::{app, input::MultilineInput, prelude::*, window::Window};
use fltk_dialogs::Notice;

#[test]
#[ignore = "requires an isolated X11 clipboard"]
fn explicit_copy_sends_only_details_and_keeps_the_notice_open() {
    let _app = app::App::default();
    let mut owner = Window::new(80, 80, 420, 160, "Clipboard test");
    let mut receiver = MultilineInput::new(10, 10, 400, 140, None);
    owner.end();
    owner.show();
    app::check();
    app::copy("Original");
    let details = "Ścieżka próbna.wav\n@origin & 50%";
    let ticket = Notice::new("Report", "Summary", "Close")
        .details(details)
        .show(&owner, |_| {})
        .unwrap();
    app::check();
    let window = app::modal().unwrap();
    let mut copy = window.child(2).unwrap();
    let mut toggle = window.child(3).unwrap();
    assert!(!copy.visible());
    toggle.do_callback();
    assert!(copy.visible());
    app::paste_text(&receiver);
    assert!(receiver.value() == "Original");
    receiver.set_value("");
    copy.do_callback();
    app::paste_text(&receiver);
    assert!(receiver.value() == details);
    assert_eq!(copy.label(), "Copy sent");
    assert!(ticket.is_open());
    ticket.dismiss();
    owner.hide();
    app::check();
}
