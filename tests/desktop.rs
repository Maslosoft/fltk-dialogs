//! Run separately on a real desktop, never as part of the display-free suite.
use fltk::{app, button::Button, draw, enums::Font, image::SvgImage, prelude::*, window::Window};
use fltk_dialogs::{Content, Error, Notice, Outcome, Style};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

fn pump() {
    // On X11 several events can arrive before the first paint. The text
    // display only updates its scrollbar visibility when it draws.
    let start = Instant::now();
    loop {
        let event = app::wait_for(0.01).unwrap();
        app::flush();
        // Some platforms always report an event, even on timeout.
        let settled = !event || start.elapsed() >= Duration::from_millis(50);
        if settled && app::modal().is_none_or(|window| !window.damage()) {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(2), "pending draw");
    }
}
fn has_scrollbar(area: &impl WidgetExt) -> bool {
    let group = area.as_group().expect("selectable message");
    (0..group.children()).any(|i| group.child(i).unwrap().visible())
}

fn check_message_fit(owner: &Window) {
    for text in ["Example complete.", "Ścieżka próbna.wav\n@origin & 50%"] {
        let ticket = Notice::new("Results", text, "Close")
            .show(owner, |_| {})
            .unwrap();
        pump();
        let dialog = app::modal().unwrap();
        let area = dialog.child(1).unwrap();
        assert!(!has_scrollbar(&area), "fitting messages need no scrollbar");
        assert_eq!(area.color(), dialog.color());
        ticket.dismiss();
        pump();
    }

    let style = Style::dark();
    let ticket = Notice::new("Report", Content::report("Two entries."), "Done")
        .style(style)
        .show(owner, |_| {})
        .unwrap();
    pump();
    let dialog = app::modal().unwrap();
    let area = dialog.child(1).unwrap();
    assert_eq!(area.color(), style.field);
    assert!(!has_scrollbar(&area));
    ticket.dismiss();
    pump();

    let ticket = Notice::new(
        "Results",
        "A long sentence with many words. ".repeat(20),
        "Close",
    )
    .show(owner, |_| {})
    .unwrap();
    pump();
    let mut dialog = app::modal().unwrap();
    let area = dialog.child(1).unwrap();
    let (x, y) = (dialog.x(), dialog.y());
    dialog.resize(x, y, 340, 185);
    pump();
    assert!(has_scrollbar(&area));
    dialog.resize(x, y, 700, 400);
    pump();
    assert!(!has_scrollbar(&area));
    ticket.dismiss();
    pump();
}

fn check_picture(owner: &Window) {
    let source = SvgImage::from_data(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="900" height="300"><rect width="900" height="300" fill="teal"/></svg>"#,
    ).unwrap();
    let ticket = Notice::new("Chart", Content::image(&source, "Five readings."), "Done")
        .show(owner, |_| {})
        .unwrap();
    pump();
    let mut window = app::modal().unwrap();
    let image = window.child(1).unwrap();
    let caption = window.child(2).unwrap();
    let action = window.child(3).unwrap();
    for width in [340, 620] {
        window.resize(window.x(), window.y(), width, window.h());
        pump();
        assert!(image.h() > 0 && image.h() <= 180 && image.w() < window.w());
        assert!(image.y() + image.h() < caption.y());
        assert!(!has_scrollbar(&caption));
        assert!(caption.y() + caption.h() < action.y() && action.has_focus());
        assert_eq!((source.w(), source.h()), (900, 300));
    }
    ticket.dismiss();
    pump();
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
    let mut window = app::modal().unwrap();
    let area = window.child(1).unwrap();
    assert_eq!(area.color(), window.color());
    assert!(!has_scrollbar(&area));
    let compact = (window.w(), window.h());
    let mut disclosure = window.child(3).unwrap();
    assert!(!window.child(2).unwrap().visible());
    assert!(window.child(4).unwrap().has_focus());
    disclosure.do_callback();
    pump();
    assert!(window.child(2).unwrap().visible() && disclosure.has_focus());
    assert!(window.h() >= compact.1);
    assert_eq!(area.color(), Style::light().field);
    let widths = (2..window.children())
        .map(|i| window.child(i).unwrap().w())
        .collect::<Vec<_>>();
    for (w, h) in [(compact.0, 200), (740, 330)] {
        window.resize(window.x(), window.y(), w, h);
        pump();
        assert!(has_scrollbar(&area));
        let mut previous_right = 0;
        for (child, width) in (2..window.children()).zip(&widths) {
            let b = window.child(child).unwrap();
            assert!(
                b.x() > previous_right && b.y() > area.y() + area.h(),
                "window {w}x{h}, child {child} at {}x{}, previous edge {previous_right}, area bottom {}",
                b.x(),
                b.y(),
                area.y() + area.h()
            );
            assert!(b.x() + b.w() <= window.w() && b.y() + b.h() <= window.h());
            assert_eq!(b.w(), *width);
            assert_eq!(b.label_font(), Font::HelveticaBold);
            draw::set_font(b.label_font(), b.label_size());
            assert!(draw::width(&b.label().replace("&&", "&")) < f64::from(b.w()));
            previous_right = b.x() + b.w();
        }
    }
    disclosure.do_callback();
    pump();
    assert!(!window.child(2).unwrap().visible() && (window.w(), window.h()) == compact);
    assert_eq!(area.color(), window.color());
    assert!(!has_scrollbar(&area));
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
    assert!(!has_scrollbar(&window.child(5).unwrap()));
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
            assert!(!has_scrollbar(&window.child(1).unwrap()));
            let palette = Style::light();
            for (id, fill, ink) in [
                (1, palette.field, palette.text),
                (2, palette.danger_fill, palette.on_accent),
                (3, palette.accent, palette.on_accent),
            ] {
                let b = window.child(index(id)).unwrap();
                assert_eq!((b.color(), b.label_color()), (fill, ink));
                assert_eq!(b.label_font(), Font::HelveticaBold);
            }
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
    check_message_fit(&owner);
    check_picture(&owner);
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
