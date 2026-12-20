//! Run separately on a real desktop, never as part of the display-free suite.
use fltk::{app, button::Button, prelude::*, window::Window};
use fltk_dialogs::{Error, Notice, Outcome};
use std::{cell::Cell, rc::Rc};

fn pump() {
    for _ in 0..5 {
        app::wait_for(0.01).unwrap();
    }
}
fn sample() -> Notice {
    Notice::new("Results", "Example complete.", "Close")
}

#[test]
#[ignore = "requires an interactive desktop"]
fn desktop_lifetime() {
    let _app = app::App::default();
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
    app::delete_widget(owner);
}
