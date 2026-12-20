//! A synthetic, file-free example using the same presentation as consumers.
use fltk::{app, button::Button, frame::Frame, prelude::*, window::Window};
use fltk_dialogs::{Action, Notice, Outcome, Question, Style, TextPrompt};
#[derive(PartialEq, Eq)]
enum Removal {
    Keep,
    Remove,
}

fn main() -> Result<(), fltk::prelude::FltkError> {
    let app = app::App::default();
    let mut window = Window::new(80, 80, 480, 230, "Dialog gallery");
    let status = Frame::new(12, 12, 456, 40, "Choose a sample");
    let mut light = Button::new(12, 68, 142, 36, "Light");
    let mut dark = Button::new(168, 68, 142, 36, "Dark report");
    let mut chain = Button::new(324, 68, 142, 36, "Follow up");
    let mut remove = Button::new(12, 116, 142, 36, "Confirmation");
    let owner = window.clone();
    let result = status.clone();
    remove.set_callback(move |_| {
        let mut output = result.clone();
        let _ = Question::new(
            "Remove entry",
            "This is a simulation. Remove the selected item?",
            [
                Action::destructive(Removal::Remove, "Remove"),
                Action::cancel(Removal::Keep, "Cancel"),
            ],
            Removal::Keep,
        )
        .show(&owner, move |choice| {
            output.set_label(match choice {
                Outcome::Accepted(Removal::Remove) => "Confirmed simulation",
                Outcome::Accepted(Removal::Keep) | Outcome::Dismissed => "Kept the item",
            })
        });
    });
    let mut three = Button::new(168, 116, 142, 36, "Three actions");
    #[derive(PartialEq, Eq)]
    enum Draft {
        Keep,
        Forget,
        Back,
    }
    let owner = window.clone();
    let result = status.clone();
    three.set_callback(move |_| {
        let mut output = result.clone();
        let _ = Question::new(
            "Example draft",
            "What should happen to this imaginary draft?",
            [
                Action::new(Draft::Keep, "Keep draft"),
                Action::destructive(Draft::Forget, "Discard"),
                Action::cancel(Draft::Back, "Cancel"),
            ],
            Draft::Back,
        )
        .style(Style::dark())
        .show(&owner, move |choice| {
            output.set_label(match choice {
                Outcome::Accepted(Draft::Keep) => "Keep selected",
                Outcome::Accepted(Draft::Forget) => "Discard selected",
                Outcome::Accepted(Draft::Back) | Outcome::Dismissed => "No change",
            })
        });
    });
    let mut text = Button::new(324, 116, 142, 36, "Text input");
    let mut masked = Button::new(12, 164, 142, 36, "Masked input");
    for (hidden, control) in [(false, &mut text), (true, &mut masked)] {
        let owner = window.clone();
        let result = status.clone();
        control.set_callback(move |_| {
            let mut output = result.clone();
            let prompt = if hidden {
                TextPrompt::new("Masked input", "Synthetic input only", "Try", "Cancel")
                    .masked()
                    .style(Style::dark())
            } else {
                TextPrompt::new(
                    "Label",
                    "Optional label (up to 12 characters)",
                    "Use",
                    "Cancel",
                )
                .initial("Sample")
                .validate(|s| {
                    if s.chars().count() > 12 {
                        Err("Use at most 12 characters.".into())
                    } else {
                        Ok(())
                    }
                })
            };
            let _ = prompt.show(&owner, move |answer| {
                output.set_label(match answer {
                    Outcome::Dismissed => "Dismissed",
                    Outcome::Accepted(_) if hidden => "Accepted",
                    Outcome::Accepted(s) if s.is_empty() => "Accepted empty text",
                    Outcome::Accepted(_) => "Accepted text",
                });
            });
        });
    }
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
