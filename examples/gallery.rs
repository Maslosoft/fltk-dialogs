//! A synthetic, file-free example using the same presentation as consumers.
//! See `examples/README.md` for screenshots and the steps for each control.
use fltk::{app, button::Button, frame::Frame, image::SvgImage, prelude::*, window::Window};
use fltk_dialogs::{Action, Content, Notice, Outcome, Question, Severity, Style, TextPrompt};
#[derive(PartialEq, Eq)]
enum Removal {
    Keep,
    Remove,
}

#[derive(PartialEq, Eq)]
enum Review {
    Continue,
    Another,
    Cancel,
}

fn review_sample(owner: &Window, mut status: Frame, available: bool) {
    use Review::*;
    let mut actions = vec![
        Action::new(Another, "Choose another"),
        Action::cancel(Cancel, "Cancel"),
    ];
    let message = if available {
        actions.insert(0, Action::destructive(Continue, "Replace"));
        "Replace the synthetic sample?"
    } else {
        "This sample is unavailable. Choose another or cancel."
    };
    let next = owner.clone();
    let _ = Question::new("Review sample", message, actions, Cancel).show(owner, move |result| {
        match result {
            Outcome::Accepted(Continue) => {
                let _ = Question::new(
                    "Second approval",
                    "Remove the optional tags too?",
                    [
                        Action::destructive(Continue, "Remove tags"),
                        Action::cancel(Cancel, "Cancel"),
                    ],
                    Cancel,
                )
                .show(&next, move |result| {
                    status.set_label(if result == Outcome::Accepted(Continue) {
                        "Both approved"
                    } else {
                        "No change"
                    })
                });
            }
            Outcome::Accepted(Another) => status.set_label("Alternative chosen"),
            _ => status.set_label("No change"),
        }
    });
}

fn review_pair(owner: &Window, mut result: Frame, index: u8) {
    let next = owner.clone();
    let _ = Question::new(
        "Review pair",
        format!("Include sample {index} of 2?"),
        [
            Action::new((index, true), "Include"),
            Action::cancel((index, false), "Cancel"),
        ],
        (index, false),
    )
    .show(owner, move |choice| {
        if choice != Outcome::Accepted((index, true)) {
            result.set_label("Pair canceled");
        } else if index == 1 {
            review_pair(&next, result, 2);
        } else {
            result.set_label("Both samples included");
        }
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app::App::default();
    if std::env::args_os().any(|arg| arg == "--standalone") {
        let answer =
            Notice::new("Standalone", "The sample is ready.", "Acknowledge").show_standalone()?;
        println!(
            "{}",
            if answer == Outcome::Accepted(()) {
                "Acknowledged"
            } else {
                "Dismissed"
            }
        );
        return Ok(());
    }
    let mut window = Window::new(80, 80, 480, 314, "Dialog gallery");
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
    let mut warning = Button::new(168, 164, 142, 36, "Warning");
    let mut failure = Button::new(324, 164, 142, 36, "Error");
    for (dark, button) in [(false, &mut warning), (true, &mut failure)] {
        let owner = window.clone();
        let result = status.clone();
        button.set_callback(move |_| {
            let mut output=result.clone();
            let report=if dark {
                Notice::new("Import interrupted","The sample is incomplete.\nChoose another sample.","Close @100%\n& return")
                .severity(Severity::Error)
                .icon_svg("invalid icon")
                .details(format!("Ścieżka próbna.wav\n@origin & 50%\n{}\nEnd of details", "sample_segment_".repeat(220)))
                .style(Style::dark())
            } else {
                Notice::new("Check the source","The example is out of date. Refresh it before continuing.","Back")
                .severity(Severity::Warning)
                .icon_svg(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><path fill="teal" d="M12 1L23 22H1Z"/><path stroke="white" stroke-width="2" d="M12 8v7m0 2v2"/></svg>"#)
                .details("Ścieżka próbna.wav\n@origin & 50%\nRefresh required")
            };
            let _=report.show(&owner,move |_| output.set_label("Report closed"));
        });
    }
    let mut limited = Button::new(12, 212, 142, 36, "Limited choices");
    let mut staged = Button::new(168, 212, 142, 36, "Two approvals");
    for (available, control) in [(false, &mut limited), (true, &mut staged)] {
        let owner = window.clone();
        let status = status.clone();
        control.set_callback(move |_| review_sample(&owner, status.clone(), available));
    }
    let mut pair = Button::new(324, 212, 142, 36, "Review pair");
    let pair_owner = window.clone();
    let pair_result = status.clone();
    pair.set_callback(move |_| review_pair(&pair_owner, pair_result.clone(), 1));
    let mut preview = Button::new(12, 260, 454, 36, "Image with caption");
    let chart = SvgImage::from_data(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="260" height="90">
        <path stroke="#b3c5cd" d="M0 20H260M0 50H260M0 80H260"/>
        <path fill="#79b8bb" d="M10 80V52H42V80ZM62 80V33H94V80ZM166 80V44H198V80ZM218 80V61H250V80Z"/>
        <path fill="#14636f" d="M114 80V7H146V80Z"/>
    </svg>"##,
    )?;
    let parent = window.clone();
    preview.set_callback(move |_| {
        let body = Content::image(&chart, "The third reading is the highest.");
        let _ = Notice::new("Five readings", body, "Close").show(&parent, |_| {});
    });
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
                    Content::report(format!("{report}End of report")),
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
    app.run()?;
    Ok(())
}
