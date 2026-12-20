//! Nonblocking, application-modal dialogs for an existing FLTK event loop.
//!
//! Call on the FLTK thread with a visible owner. Keep pumping events. Closing
//! the dialog, Escape or losing the owner delivers [`Outcome::Dismissed`].
//! Presentation errors are returned directly and never run the callback.
//! For a pre-loop or post-loop notice with no owner, see [`Notice::show_standalone`].
//!
//! ```no_run
//! use fltk::{app, prelude::*, window::Window};
//! use fltk_dialogs::{Notice, Outcome};
//!
//! let app = app::App::default();
//! let mut owner = Window::new(80, 80, 400, 200, "Example");
//! owner.end();
//! owner.show();
//! Notice::new("Export", "Finished processing three items.", "Close")
//!     .show(&owner, |result| {
//!         if result == Outcome::Accepted(()) { println!("Acknowledged"); }
//!     }).unwrap();
//! app.run().unwrap();
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

// Keep the public quick-start snippets in sync with the actual API.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

mod content;
pub use content::Content;
mod diagnostics;
pub use diagnostics::Severity;
mod field;
pub use field::TextPrompt;
mod lifetime;
mod question;
mod row;
pub use question::{Action, Question};
mod presentation;

use fltk::{
    enums::{Color, Font},
    window::Window,
};
pub use lifetime::Dialog;
use std::fmt;

/// Dismissal is always distinct from an explicitly accepted result.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Outcome<T> {
    /// The user activated an enabled action.
    Accepted(T),
    /// Input cancellation, Escape, window close, programmatic dismissal or owner loss.
    Dismissed,
}

/// Failure to present a dialog. No later result will be delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// Initialize FLTK and use the thread running the UI.
    WrongThread,
    /// The owner was hidden or destroyed.
    OwnerUnavailable,
    /// Another modal interaction already has the application.
    Busy,
    /// Invalid text or style. In particular, embedded NUL is never truncated.
    InvalidRequest,
    /// Duplicate actions, ambiguous cancel behavior or unsafe initial focus.
    InvalidActions,
    /// The work area cannot fit the controls.
    NoSpace,
    /// The window could not be shown.
    NotShown,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::WrongThread => "Dialogs require the initialized FLTK thread.",
            Self::OwnerUnavailable => "The dialog owner is unavailable.",
            Self::Busy => "Finish the active dialog first.",
            Self::InvalidActions => "Supply distinct actions, a cancel action and a safe default.",
            Self::InvalidRequest => "Invalid dialog text or appearance.",
            Self::NoSpace => "The work area is too small for this dialog.",
            Self::NotShown => "The dialog could not be shown.",
        })
    }
}
impl std::error::Error for Error {}

/// Per-window colors and font. No global palette or scheme changes.
#[derive(Clone, Copy)]
pub struct Style {
    /// Window background.
    pub surface: Color,
    /// Background of input fields and inset reports.
    pub field: Color,
    /// Main text.
    pub text: Color,
    /// Primary action.
    pub accent: Color,
    /// Label on primary and destructive fills.
    pub on_accent: Color,
    /// Keyboard focus ring.
    pub focus: Color,
    /// Validation text and error symbols.
    pub danger: Color,
    /// Filled background of destructive actions.
    pub danger_fill: Color,
    /// Body typeface.
    pub font: Font,
    /// Logical body font size, 10 through 24.
    pub size: i32,
}
impl Style {
    /// Light neutral palette.
    pub fn light() -> Self {
        Self {
            surface: Color::from_rgb(241, 245, 248),
            field: Color::White,
            text: Color::from_rgb(26, 39, 50),
            accent: Color::from_rgb(20, 99, 111),
            on_accent: Color::White,
            focus: Color::from_rgb(9, 67, 181),
            danger: Color::from_rgb(169, 40, 44),
            danger_fill: Color::from_rgb(169, 40, 44),
            font: Font::Helvetica,
            size: 14,
        }
    }
    /// Dark neutral palette.
    pub fn dark() -> Self {
        Self {
            surface: Color::from_rgb(37, 43, 50),
            field: Color::from_rgb(24, 30, 35),
            text: Color::from_rgb(231, 239, 243),
            accent: Color::from_rgb(15, 112, 110),
            on_accent: Color::White,
            focus: Color::from_rgb(132, 186, 255),
            danger: Color::from_rgb(255, 157, 150),
            danger_fill: Color::from_rgb(183, 63, 49),
            font: Font::Helvetica,
            size: 14,
        }
    }
}

/// A titled, selectable information message with one named action.
pub struct Notice {
    title: String,
    message: Content,
    label: String,
    style: Style,
    report: diagnostics::Report,
}
impl Notice {
    /// Supply Unicode text, a report or a captioned image. See [`Content`].
    pub fn new(
        title: impl Into<String>,
        message: impl Into<Content>,
        acknowledge: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            label: acknowledge.into(),
            style: Style::light(),
            report: diagnostics::Report::default(),
        }
    }
    /// Override this dialog's appearance.
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
    /// Display a written severity and a local symbol alongside the title.
    pub fn severity(mut self, severity: Severity) -> Self {
        self.report.severity = Some(severity);
        self
    }
    /// Optional trusted SVG artwork for the severity. Invalid or absent
    /// artwork uses a built-in shape. No path is opened by this method.
    pub fn icon_svg(mut self, svg: impl Into<String>) -> Self {
        self.report.svg = Some(svg.into());
        self
    }
    /// Add initially collapsed, selectable text. Only pass information the
    /// user may share. Explicit Copy details sends exactly this text to FLTK.
    /// The caller is responsible for filtering sensitive data.
    pub fn details(mut self, details: impl Into<String>) -> Self {
        self.report.details = Some(details.into());
        self
    }
    /// Show immediately and return. The callback runs at most once, after
    /// retiring the dialog and restoring any still-valid focus target. It can
    /// open another dialog. FLTK modality blocks input to other app windows.
    pub fn show(
        self,
        owner: &Window,
        done: impl FnOnce(Outcome<()>) + 'static,
    ) -> Result<Dialog, Error> {
        self.present(Some(owner), done)
    }

    /// Acknowledge one notice on the initialized UI thread **before** the
    /// application loop starts or **after** it ends, with no visible windows.
    /// This drives FLTK only for the lifetime of the notice. Enter on the
    /// action accepts it. Escape and window close return [`Outcome::Dismissed`].
    ///
    /// Never call from an event handler or timer. Use [`Self::show`] while
    /// running. A visible FLTK window, a dialog completion or a recursive
    /// standalone call returns [`Error::Busy`]. The host must ensure its
    /// own event loop is stopped and unrelated callbacks are quiescent.
    ///
    /// ```no_run
    /// use fltk_dialogs::{Notice, Outcome};
    /// let _app = fltk::app::App::default();
    /// let answer = Notice::new("Complete", "The report is ready.", "Close")
    ///     .show_standalone().unwrap();
    /// if answer == Outcome::Dismissed { println!("Dismissed"); }
    /// ```
    pub fn show_standalone(self) -> Result<Outcome<()>, Error> {
        lifetime::standalone(|done| self.present(None, done))
    }

    fn present(
        self,
        owner: Option<&Window>,
        done: impl FnOnce(Outcome<()>) + 'static,
    ) -> Result<Dialog, Error> {
        let control = presentation::Control {
            label: self.label,
            role: question::Role::Regular,
            initial: true,
        };
        let spec = presentation::Spec {
            title: self.title,
            message: self.message,
            style: self.style,
            controls: vec![control],
        };
        presentation::present(
            owner,
            spec,
            None,
            self.report,
            Box::new(move |result| {
                done(match result {
                    Outcome::Accepted(_) => Outcome::Accepted(()),
                    Outcome::Dismissed => Outcome::Dismissed,
                })
            }),
        )
    }
}
