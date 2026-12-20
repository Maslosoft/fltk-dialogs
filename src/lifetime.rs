use crate::{
    Error, Outcome,
    presentation::{Layout, WorkArea},
};
use fltk::{app, prelude::*, text::TextBuffer, widget::Widget, window::Window};
use std::{
    cell::{Cell, RefCell},
    marker::PhantomData,
    rc::Rc,
};

/// A cancellation ticket for one presentation on the UI thread. Dropping
/// the ticket leaves the dialog open. A ticket never targets a later window.
#[derive(Clone, Copy)]
pub struct Dialog {
    id: u64,
    local: PhantomData<Rc<()>>,
}
impl Dialog {
    /// Whether this presentation is still awaiting a result.
    pub fn is_open(self) -> bool {
        CURRENT.with_borrow(|slot| slot.matches(self.id))
    }
    /// Cancel an outstanding dialog, for example before hiding its owner.
    /// Repeated calls and stale tickets do nothing.
    pub fn dismiss(self) {
        finish(self, Outcome::Dismissed)
    }
}

// All FLTK modal windows share a single input scope. Callbacks retain only
// the ticket. No widget captures its owner, user callback or text buffer.
struct Slot<T> {
    generation: u64,
    value: Option<T>,
}
impl<T> Slot<T> {
    const fn new() -> Self {
        Self {
            generation: 0,
            value: None,
        }
    }
    fn next(&self) -> Result<u64, Error> {
        if self.value.is_some() {
            return Err(Error::Busy);
        }
        self.generation.checked_add(1).ok_or(Error::Busy)
    }
    fn put(&mut self, id: u64, value: T) {
        debug_assert_eq!(self.next(), Ok(id));
        self.generation = id;
        self.value = Some(value);
    }
    fn matches(&self, id: u64) -> bool {
        self.generation == id && self.value.is_some()
    }
    fn take(&mut self, id: u64) -> Option<T> {
        if self.matches(id) {
            self.value.take()
        } else {
            None
        }
    }
}

pub(super) type Completion = Box<dyn FnOnce(Outcome<usize>)>;
pub(super) struct Active {
    pub window: Window,
    pub owner: Option<Window>,
    pub previous: Option<Widget>,
    pub buffers: Vec<TextBuffer>,
    pub work: WorkArea,
    pub layout: Layout,
    pub done: Completion,
}
thread_local! {
    static IN_DISPATCH: Cell<bool> = const { Cell::new(false) };
    static CURRENT:RefCell<Slot<Active>>=const{RefCell::new(Slot::new())};
    // One capture-free FLTK check per UI thread. It neither spins an idle
    // loop nor allocates a timer per dialog. Never invoke user code borrowed.
    static WATCH:()={app::add_check(|_| check_owner());};
}

// A completion can synchronously close its owner or dismiss another ticket.
// A standalone wait is forbidden through that entire stack, including the
// interval after retiring the slot when there may no longer be any windows.
struct Dispatch(bool);
impl Dispatch {
    fn enter() -> Self {
        Self(IN_DISPATCH.replace(true))
    }
}
impl Drop for Dispatch {
    fn drop(&mut self) {
        IN_DISPATCH.set(self.0);
    }
}

fn require_ui() -> Result<(), Error> {
    if !app::is_initialized() || !app::is_ui_thread() {
        return Err(Error::WrongThread);
    }
    Ok(())
}

pub(super) fn standalone(
    show: impl FnOnce(Box<dyn FnOnce(Outcome<()>)>) -> Result<Dialog, Error>,
) -> Result<Outcome<()>, Error> {
    require_ui()?;
    if IN_DISPATCH.get() || app::first_window().is_some() {
        return Err(Error::Busy);
    }
    let _scope = Dispatch::enter();
    let result = Rc::new(Cell::new(None));
    let answer = result.clone();
    let dialog = show(Box::new(move |out| answer.set(Some(out))))?;
    // FLTK wait returns false when the last window goes away. A direct
    // external hide can precede the owner check, so retire any leftover slot.
    while dialog.is_open() && app::wait() {}
    dialog.dismiss();
    // Service the deferred widget deletion even at the end of the program.
    app::check();
    result.take().ok_or(Error::NotShown)
}

fn visible(win: &Window) -> bool {
    !win.was_deleted() && win.shown()
}
fn check_owner() {
    let lost = CURRENT.with_borrow(|slot| {
        let live = slot.value.as_ref()?;
        (live.owner.as_ref().is_some_and(|w| !visible(w)) || !visible(&live.window)).then_some(
            Dialog {
                id: slot.generation,
                local: PhantomData,
            },
        )
    });
    if let Some(ticket) = lost {
        ticket.dismiss();
        return;
    }
    // FLTK provides logical coordinates. A monitor/scale change can shrink
    // the available rectangle while the dialog is still open.
    let moved = CURRENT.with_borrow_mut(|slot| {
        let live = slot.value.as_mut()?;
        let work = app::screen_work_area(live.window.screen_num());
        if work == live.work {
            return None;
        }
        live.work = work;
        Some((live.layout, live.window.clone(), work))
    });
    if let Some((layout, window, work)) = moved {
        layout.refit(window, work);
    }
}
pub(super) fn prepare(owner: Option<&Window>) -> Result<Dialog, Error> {
    require_ui()?;
    if owner.is_some_and(|w| !visible(w)) {
        return Err(Error::OwnerUnavailable);
    }
    if app::modal().is_some_and(|w| owner.is_none_or(|o| !w.is_same(o))) {
        return Err(Error::Busy);
    }
    let id = CURRENT.with_borrow(Slot::next)?;
    Ok(Dialog {
        id,
        local: PhantomData,
    })
}
pub(super) fn register(ticket: Dialog, live: Active) {
    WATCH.with(|_| {});
    CURRENT.with_borrow_mut(|slot| slot.put(ticket.id, live));
}

pub(super) fn finish(ticket: Dialog, result: Outcome<usize>) {
    let Some(mut live) = CURRENT.with_borrow_mut(|slot| slot.take(ticket.id)) else {
        return;
    };
    let _scope = Dispatch::enter();
    let owner_alive = live.owner.as_ref().is_none_or(visible);
    let shown = visible(&live.window);
    if shown {
        live.window.hide();
    }
    // WidgetBase::delete destroys immediately in fltk-rs. The button callback
    // may still be on the native stack. Keep the display buffer alive until
    // after destruction on the next event-loop turn.
    let mut retired = Some((live.window, live.buffers));
    app::awake_callback(move || {
        if let Some((window, _buffer)) = retired.take()
            && !window.was_deleted()
        {
            app::delete_widget(window);
        }
    });
    if owner_alive
        && let Some(owner) = live.owner.as_ref()
        && app::modal().is_none_or(|m| m.is_same(owner))
        && let Some(mut focus) = live.previous
        && !focus.was_deleted()
        && focus.inside(owner)
        && focus.active_r()
        && focus.visible_r()
    {
        let _ = focus.take_focus();
    }
    (live.done)(if owner_alive && shown {
        result
    } else {
        Outcome::Dismissed
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejected_open_and_duplicate_close_cannot_finish_the_next_request() {
        let mut slot = Slot::new();
        let first = slot.next().unwrap();
        slot.put(first, 1);
        assert_eq!(slot.next(), Err(Error::Busy));
        assert_eq!(slot.take(first), Some(1));
        assert!(slot.take(first).is_none());
        let next = slot.next().unwrap();
        slot.put(next, 2);
        assert!(slot.take(first).is_none());
        assert_eq!(slot.take(next), Some(2));
        assert!(slot.next().is_ok());
    }
    #[test]
    fn standalone_requires_initialization_and_dispatch_guards_nest() {
        assert!(matches!(
            crate::Notice::new("One", "Two", "Close").show_standalone(),
            Err(Error::WrongThread)
        ));
        {
            let _callback = Dispatch::enter();
            {
                let _nested = Dispatch::enter();
                assert!(IN_DISPATCH.get());
            }
            assert!(IN_DISPATCH.get());
        }
        assert!(!IN_DISPATCH.get());
    }
    #[test]
    fn callback_can_open_again_after_release() {
        let shared = Rc::new(RefCell::new(Slot::<Box<dyn FnOnce()>>::new()));
        let weak = Rc::downgrade(&shared);
        let call = move || weak.upgrade().unwrap().borrow_mut().put(2, Box::new(|| {}));
        shared
            .borrow_mut()
            .put(1, Box::new(call) as Box<dyn FnOnce()>);
        let done = shared.borrow_mut().take(1).unwrap();
        done();
        assert!(shared.borrow().matches(2));
    }
}
