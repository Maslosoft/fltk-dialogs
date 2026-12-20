//! A synthetic, file-free example using the same presentation as consumers.
use fltk::{app, button::Button, frame::Frame, prelude::*, window::Window};
use fltk_dialogs::{Notice, Outcome, Style};

fn main() -> Result<(), fltk::prelude::FltkError> {
    let app = app::App::default();
    let mut window = Window::new(80, 80, 480, 180, "Dialog gallery");
    let status = Frame::new(12, 12, 456, 40, "Choose a sample");
    let mut light = Button::new(12, 68, 142, 36, "Light");
    let mut dark = Button::new(168, 68, 142, 36, "Dark report");
    let mut chain = Button::new(324, 68, 142, 36, "Follow up");
    window.end();
    for (index, button) in [&mut light, &mut dark, &mut chain].into_iter().enumerate() {
        let owner = window.clone();
        let mut status = status.clone();
        button.set_callback(move |_| {
            let mut output = status.clone();
            let follow = owner.clone();
            let mut sample = Notice::new("Results", "All three items are ready.", "Close");
            if index == 1 {
                let report = (1..=80)
                    .map(|i| format!("Reading {i}    The instrument is ready.\n"))
                    .collect::<String>();
                sample = Notice::new(
                    "Measurement report",
                    format!("{report}End of report"),
                    "Done",
                )
                .style(Style::dark());
            }
            if let Err(error) = sample.show(&owner, move |result| {
                output.set_label(if result == Outcome::Dismissed {
                    "Dismissed"
                } else {
                    "Acknowledged"
                });
                if index == 2 && result == Outcome::Accepted(()) {
                    let _ = Notice::new("Next step", "The next step is ready.", "Finish")
                        .show(&follow, move |_| output.set_label("Finished"));
                }
            }) {
                status.set_label(&error.to_string());
            }
        });
    }
    window.show();
    app.run()
}
