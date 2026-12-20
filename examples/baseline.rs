//! Stock FLTK reference. None of these buttons accesses a file or changes data.
//! See the stock dialog screenshots in `examples/README.md`.

use fltk::{app, button::Button, dialog, frame::Frame, prelude::*, window::Window};

fn main() -> Result<(), FltkError> {
    let app = app::App::default();
    let mut window = Window::new(100, 100, 460, 140, "Stock FLTK dialogs");
    let mut status = Frame::new(12, 12, 436, 40, "Choose a dialog to inspect");
    let mut info = Button::new(20, 72, 128, 40, "Information");
    let mut alert = Button::new(166, 72, 128, 40, "Warning");
    let mut confirm = Button::new(312, 72, 128, 40, "Question");
    window.end();

    info.set_callback(|_| dialog::message_default("Report complete.\n3 items processed."));
    alert.set_callback(|_| dialog::alert_default("Cannot open “Ścieżka próbna.wav”."));
    confirm.set_callback(move |_| {
        let reply = dialog::choice2_default("Save changes?", "Cancel", "Discard", "Save");
        status.set_label(match reply {
            Some(0) => "Cancel",
            Some(1) => "Discard",
            Some(2) => "Save",
            _ => "Dismissed",
        });
    });

    window.show();
    app.run()
}
