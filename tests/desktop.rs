//! Run separately on a real desktop, never as part of the display-free suite.
use fltk::{app, button::Button, prelude::*, window::Window};
use fltk_dialogs::{Error, Notice, Outcome};
use std::{cell::Cell, rc::Rc};

fn pump() {
    for _ in 0..5 {
        app::wait_for(0.01).unwrap();
    }
}
fn check_pair(owner: &Window) {
    use fltk_dialogs::{Action, Question};
    let question = |id| {
        Question::new(
            "Pair",
            "Include sample?",
            [
                Action::new((id, true), "Include"),
                Action::cancel((id, false), "Cancel"),
            ],
            (id, false),
        )
    };
    let state = Rc::new(Cell::new(0));
    let result = state.clone();
    let next_owner = owner.clone();
    let first = question(1)
        .show(owner, move |answer| {
            if answer == Outcome::Accepted((1, true)) {
                result.set(1);
                question(2)
                    .show(&next_owner, move |answer| {
                        if answer == Outcome::Accepted((2, true)) {
                            result.set(2);
                        }
                    })
                    .unwrap();
            }
        })
        .unwrap();
    pump();
    app::modal().unwrap().child(2).unwrap().do_callback();
    pump();
    assert_eq!(state.get(), 1);
    first.dismiss();
    let next = app::modal().unwrap();
    assert!(next.child(3).unwrap().has_focus());
    next.child(2).unwrap().do_callback();
    pump();
    assert_eq!(state.get(), 2);
    assert!(app::modal().is_none());
}
fn check_details(owner: &Window) {
    use fltk_dialogs::Severity;
    let result = Rc::new(Cell::new(0));
    let out = result.clone();
    let ticket = Notice::new("Example", "Review this report.", "Return @ & 100%")
        .severity(Severity::Error)
        .icon_svg("invalid")
        .details(format!("Ścieżka próbna.wav\n{}", "segment".repeat(400)))
        .show(owner, move |_| out.set(out.get() + 1))
        .unwrap();
    pump();
    let window = app::modal().unwrap();
    let compact = window.h();
    let mut disclosure = window.child(3).unwrap();
    assert!(!window.child(2).unwrap().visible());
    assert!(window.child(4).unwrap().has_focus());
    disclosure.do_callback();
    pump();
    assert!(window.child(2).unwrap().visible() && disclosure.has_focus());
    assert!(window.h() >= compact);
    for child in 2..window.children() {
        let b = window.child(child).unwrap();
        assert!(
            b.x() >= 0 && b.y() >= 0 && b.x() + b.w() <= window.w() && b.y() + b.h() <= window.h()
        );
    }
    disclosure.do_callback();
    pump();
    assert!(!window.child(2).unwrap().visible() && window.h() == compact);
    assert_eq!(result.get(), 0);
    ticket.dismiss();
    pump();
    assert_eq!(result.get(), 1);
}

fn check_field(owner: &Window) {
    use fltk::input::InputType;
    use fltk_dialogs::TextPrompt;
    let answer = Rc::new(Cell::new(None));
    let out = answer.clone();
    let ticket = TextPrompt::new("Label", "Value", "OK", "Back")
        .initial("draft")
        .validate(|s| {
            if s == "draft" {
                Err("Choose another value".into())
            } else {
                Ok(())
            }
        })
        .show(owner, move |r| out.set(Some(r)))
        .unwrap();
    pump();
    let window = app::modal().unwrap();
    let field = window.child(4).unwrap();
    let mut submit = window.child(2).unwrap();
    assert!(field.has_focus());
    submit.do_callback();
    pump();
    assert!(ticket.is_open() && field.has_focus());
    assert!(window.child(5).unwrap().visible());
    assert!(answer.take().is_none());
    ticket.dismiss();
    pump();
    assert!(answer.take() == Some(Outcome::Dismissed));
    let out = answer.clone();
    TextPrompt::new("Label", "Optional value", "OK", "Back")
        .show(owner, move |r| out.set(Some(r)))
        .unwrap();
    pump();
    app::modal().unwrap().child(2).unwrap().do_callback();
    pump();
    assert!(answer.take() == Some(Outcome::Accepted(String::new())));
    let out = answer.clone();
    TextPrompt::new("Demo", "Synthetic", "OK", "Back")
        .masked()
        .show(owner, move |r| out.set(Some(r)))
        .unwrap();
    pump();
    let window = app::modal().unwrap();
    assert!(window.child(4).unwrap().get_type::<InputType>() == InputType::Secret);
    window.child(3).unwrap().do_callback();
    pump();
    assert!(answer.take() == Some(Outcome::Dismissed));
}
fn check_three_actions(owner: &Window) {
    use fltk_dialogs::{Action, Question};
    for shift in 0..3 {
        for expected in [1, 2, 3] {
            let mut actions = [
                Action::cancel(1, "Identical"),
                Action::destructive(2, "Identical"),
                Action::new(3, "Identical"),
            ];
            actions.rotate_left(shift);
            let selected = Rc::new(Cell::new(None));
            let out = selected.clone();
            Question::new("Example", "Choose one.", actions, 1)
                .show(owner, move |r| out.set(Some(r)))
                .unwrap();
            pump();
            let window = app::modal().unwrap();
            let index = |id: i32| window.children() - 3 + (id - 1 + 3 - shift as i32) % 3;
            assert!(window.child(index(1)).unwrap().has_focus());
            window.child(index(expected)).unwrap().do_callback();
            pump();
            assert!(selected.get() == Some(Outcome::Accepted(expected)));
        }
    }
}

fn check_choice(owner: &Window) {
    use fltk_dialogs::{Action, Question};
    for reversed in [true, false] {
        let result = Rc::new(Cell::new(None));
        let out = result.clone();
        let mut actions = [Action::cancel(1, "Keep"), Action::destructive(2, "Remove")];
        if reversed {
            actions.reverse();
        }
        Question::new("Example", "Choose one.", actions, 1)
            .show(owner, move |answer| out.set(Some(answer)))
            .unwrap();
        pump();
        let window = app::modal().unwrap();
        let mut focused = app::focus().unwrap();
        assert_eq!(focused.label(), "Keep");
        focused.do_callback();
        window.child(window.children() - 1).unwrap().do_callback();
        pump();
        assert!(result.get() == Some(Outcome::Accepted(1)));
    }
}

fn check_standalone() {
    assert!(matches!(
        Notice::new("Invalid", "A\0B", "Close").show_standalone(),
        Err(Error::InvalidRequest)
    ));
    for accept in [true, false, true] {
        let nested = Rc::new(Cell::new(false));
        let seen = nested.clone();
        let retired = Rc::new(Cell::new(None));
        let shown = retired.clone();
        app::awake_callback(move || {
            let mut window = app::modal().unwrap();
            seen.set(matches!(sample().show_standalone(), Err(Error::Busy)));
            shown.set(Some(window.as_base_widget()));
            if accept {
                window.child(window.children() - 1).unwrap().do_callback();
            } else {
                window.do_callback();
            }
        });
        let result = sample().show_standalone().unwrap();
        assert!(nested.get());
        assert!(
            result
                == if accept {
                    Outcome::Accepted(())
                } else {
                    Outcome::Dismissed
                }
        );
        assert!(app::first_window().is_none());
        assert!(retired.take().unwrap().was_deleted());
    }
}

fn sample() -> Notice {
    Notice::new("Results", "Example complete.", "Close")
}

#[test]
#[ignore = "requires an interactive desktop"]
fn desktop_lifetime() {
    let _app = app::App::default();
    check_standalone();
    let mut owner = Window::new(60, 60, 460, 180, "Test owner");
    let mut origin = Button::new(30, 40, 120, 36, "Open");
    owner.end();
    let results = Rc::new(Cell::new(0));
    let count = results.clone();
    assert!(matches!(
        sample().show(&owner, move |_| count.set(100)),
        Err(Error::OwnerUnavailable)
    ));
    owner.show();
    pump();
    assert!(matches!(sample().show_standalone(), Err(Error::Busy)));
    origin.take_focus().unwrap();
    let second_owner = owner.clone();
    let count = results.clone();
    let token = sample()
        .show(&owner, move |out| {
            if out == Outcome::Accepted(()) {
                count.set(count.get() + 1);
                let _ = sample().show(&second_owner, move |out| {
                    if out == Outcome::Dismissed {
                        count.set(count.get() + 1)
                    }
                });
            }
        })
        .unwrap();
    pump();
    assert!(token.is_open());
    let count = results.clone();
    assert!(matches!(
        sample().show(&owner, move |_| count.set(100)),
        Err(Error::Busy)
    ));
    let mut first = app::modal().unwrap();
    let mut action = first.child(first.children() - 1).unwrap();
    assert!(action.has_focus());
    action.do_callback();
    assert_eq!(results.get(), 1);
    assert!(!token.is_open());
    token.dismiss();
    first.do_callback();
    pump();
    assert!(first.was_deleted());
    let mut next = app::modal().unwrap();
    next.do_callback();
    pump();
    assert_eq!(results.get(), 2);
    assert!(app::modal().is_none());
    assert!(origin.has_focus());
    for _ in 0..8 {
        let count = results.clone();
        let token = sample()
            .show(&owner, move |out| {
                if out == Outcome::Dismissed {
                    count.set(count.get() + 1)
                }
            })
            .unwrap();
        token.dismiss();
        token.dismiss();
        pump();
    }
    assert_eq!(results.get(), 10);
    let count = results.clone();
    let token = sample()
        .show(&owner, move |out| {
            if out == Outcome::Dismissed {
                count.set(count.get() + 1)
            }
        })
        .unwrap();
    owner.hide();
    pump();
    assert!(!token.is_open());
    assert!(app::modal().is_none());
    assert_eq!(results.get(), 11);
    owner.show();
    pump();
    check_pair(&owner);
    check_details(&owner);
    check_field(&owner);
    check_choice(&owner);
    check_three_actions(&owner);
    let count = results.clone();
    let ticket = sample()
        .show(&owner, move |out| {
            if out == Outcome::Dismissed && matches!(sample().show_standalone(), Err(Error::Busy)) {
                count.set(count.get() + 1);
            }
        })
        .unwrap();
    app::delete_widget(owner);
    pump();
    ticket.dismiss();
    assert_eq!(results.get(), 12);
    assert!(app::first_window().is_none());
    check_standalone();
}
