//! Message presentation stays independent of the action and its result.
use fltk::{
    enums::Align,
    frame::Frame,
    prelude::*,
    text::{TextBuffer, TextDisplay, WrapMode},
};

/// A dialog body. Ordinary strings produce selectable text on the dialog
/// surface. All text wraps and scrolls when the available space runs out.
///
/// ```no_run
/// # use fltk_dialogs::{Content, Error, Notice};
/// # fn example(owner: &fltk::window::Window) -> Result<(), Error> {
/// Notice::new("Results", Content::report("Line one\nLine two"), "Done")
///     .show(owner, |_| {})?;
/// # Ok(()) }
/// ```
pub struct Content {
    pub(super) text: String,
    pub(super) inset: bool,
    pub(super) image: Option<Box<dyn ImageExt>>,
}

impl Content {
    /// Plain selectable text, also used for string arguments.
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            inset: false,
            image: None,
        }
    }

    /// Keep a distinct reading area, for example for Help or a report.
    /// A vertical scrollbar appears only when the text overflows.
    pub fn report(text: impl Into<String>) -> Self {
        Self {
            inset: true,
            ..Self::text(text)
        }
    }

    /// Display an image above a visible, selectable caption. Call on the
    /// FLTK thread. The dialog owns a copy and preserves its aspect ratio.
    pub fn image<I: ImageExt + 'static>(image: &I, caption: impl Into<String>) -> Self {
        Self {
            image: Some(Box::new(image.copy())),
            ..Self::text(caption)
        }
    }
}

impl<S: Into<String>> From<S> for Content {
    fn from(text: S) -> Self {
        Self::text(text)
    }
}

// Fl_Text_Display with a flat frame has 3 px side margins and 1 px
// top/bottom margins. AtBounds can reserve a scrollbar even for one line.
// Probe the full width first using FLTK's own glyph and word wrapping.
// skip_lines stops at the viewport edge, including for very long reports.
pub(super) fn reflow(area: &mut TextDisplay, buffer: &TextBuffer, line: i32) {
    let rows = ((area.h() - 2) / line.max(1)).max(1);
    area.set_scrollbar_align(Align::empty());
    area.wrap_mode(WrapMode::AtPixel, (area.w() - 6).max(1));
    if area.skip_lines(0, rows, true) < buffer.length() {
        area.set_scrollbar_align(Align::Right);
        area.wrap_mode(WrapMode::AtBounds, 0);
    } else {
        area.scroll(1, 0);
    }
    area.redraw();
}

pub(super) fn watch(area: &mut TextDisplay, buffer: &TextBuffer, line: i32) {
    reflow(area, buffer, line);
    let buffer = buffer.clone();
    area.resize_callback(move |area, _, _, _, _| reflow(area, &buffer, line));
}

pub(super) fn illustration(mut image: Box<dyn ImageExt>, x: i32, y: i32, w: i32, h: i32) {
    let mut frame = Frame::new(x, y, w, h, None);
    frame.draw(move |frame| {
        image.scale(frame.w(), frame.h(), true, false);
        image.draw(
            frame.x() + (frame.w() - image.w()) / 2,
            frame.y() + (frame.h() - image.h()) / 2,
            image.w(),
            image.h(),
        );
    });
}
