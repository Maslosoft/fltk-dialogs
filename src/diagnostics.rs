//! Optional severity and disclosure. All text destined for the clipboard
//! comes from the details argument, never the active input or a log stream.
use crate::{
    Dialog, Error, Style, content,
    presentation::{Control, Layout, place},
    question::Role,
    row::draw_action,
};
use fltk::{
    app,
    button::Button,
    draw,
    frame::Frame,
    image::SvgImage,
    prelude::*,
    text::{TextBuffer, TextDisplay},
};

/// An explicit text classification. Color and an optional icon supplement it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// An informational message.
    Information,
    /// Something requires attention.
    Warning,
    /// An operation failed.
    Error,
}

#[derive(Default)]
pub(super) struct Report {
    pub severity: Option<Severity>,
    pub svg: Option<String>,
    pub details: Option<String>,
}

impl Report {
    pub fn prepare(&self, controls: &mut Vec<Control>) -> Result<(), Error> {
        if let Some(text) = &self.details {
            if text.trim().is_empty() || text.contains('\0') || text.len() > i32::MAX as usize {
                return Err(Error::InvalidRequest);
            }
            // Only notices supply a report. Keep acknowledgment last, with
            // initial focus. Both disclosure controls are nonterminal.
            let extra = ["Copy details", "Show details"].map(|label| Control {
                label: label.to_owned(),
                role: Role::Cancel,
                initial: false,
            });
            controls.splice(0..0, extra);
        }
        Ok(())
    }

    pub fn title(&self, text: &str) -> String {
        match self.severity {
            Some(Severity::Warning) => format!("Warning  ·  {text}"),
            Some(Severity::Error) => format!("Error  ·  {text}"),
            Some(Severity::Information) => format!("Information  ·  {text}"),
            None => text.to_owned(),
        }
    }

    pub fn heading(&self, heading: &mut Frame, title: String, style: Style) {
        let severity = self.severity;
        let mut icon = self
            .svg
            .as_deref()
            .filter(|svg| !svg.contains('\0') && svg.contains("<svg"))
            .and_then(|svg| SvgImage::from_data(svg).ok())
            .filter(|image| image.w() > 0 && image.h() > 0);
        if let Some(image) = icon.as_mut() {
            image.scale(24, 24, true, true);
        }
        heading.draw(move |f| {
            draw::push_clip(f.x(), f.y(), f.w(), f.h());
            let mut x = f.x();
            let y = f.y() + f.h() / 2;
            if let Some(level) = severity {
                if let Some(image) = &mut icon {
                    image.draw(x, y - 12, 24, 24);
                } else {
                    draw::set_draw_color(match level {
                        Severity::Error => style.danger,
                        Severity::Warning => style.text,
                        Severity::Information => style.accent,
                    });
                    draw::draw_arc(x + 2, y - 10, 20, 20, 0., 360.);
                    draw::set_font(style.font, 15);
                    let mark = if level == Severity::Information {
                        "i"
                    } else {
                        "!"
                    };
                    draw::draw_text(mark, x + 12 - (draw::width(mark) / 2.) as i32, y + 5);
                }
                x += 32;
            }
            draw::set_font(style.font, style.size + 3);
            draw::set_draw_color(style.text);
            draw::draw_text(&title, x, y + draw::height() / 2 - draw::descent());
            draw::pop_clip();
        });
    }
}

fn send(text: &str) -> bool {
    app::copy(text);
    // FLTK 1.5.24 on X11 compares MIME pointers for a selection it owns.
    // fltk-rs passes a fresh CString, so the format probe rejects our own
    // text. Report dispatch on Linux without reading the user's clipboard.
    cfg!(target_os = "linux") || app::clipboard_contains(app::ClipboardContent::Text)
}

fn copy_label(details: &str, write: impl FnOnce(&str) -> bool) -> &'static str {
    if write(details) {
        "Copy sent"
    } else {
        "Copy failed"
    }
}

pub(super) struct Disclosure {
    pub ticket: Dialog,
    pub style: Style,
    pub line: i32,
    pub collapsed: Layout,
    pub expanded: Layout,
    pub summary: String,
    pub details: String,
}
impl Disclosure {
    pub fn attach(self, buttons: &mut [Button], mut area: TextDisplay, mut buffer: TextBuffer) {
        for b in &mut buttons[..2] {
            b.draw(move |button| {
                draw_action(button, &[button.label()], self.style);
            });
        }
        let mut copy = buttons[0].clone();
        copy.hide();
        let mut open = false;
        let compact_color = area.color();
        let expanded = format!("{}\n\n{}", self.summary, self.details);
        copy.set_callback(move |button| {
            if self.ticket.is_open() {
                button.set_label(copy_label(&self.details, send));
            }
        });
        buttons[1].set_callback(move |toggle| {
            if !self.ticket.is_open() {
                return;
            }
            let Some(mut window) = toggle.window() else {
                return;
            };
            open = !open;
            let layout = if open {
                toggle.set_label("Hide details");
                copy.set_label("Copy details");
                copy.show();
                buffer.set_text(&expanded);
                self.expanded
            } else {
                toggle.set_label("Show details");
                copy.hide();
                buffer.set_text(&self.summary);
                self.collapsed
            };
            area.set_color(if open {
                self.style.field
            } else {
                compact_color
            });
            area.scroll(1, 0);
            let work = app::screen_work_area(window.screen_num());
            let (x, y, w, h) = place(work, (window.x(), window.y()), layout);
            window.resize(x, y, w, h);
            // Disclosure can change the text without changing either dimension.
            content::reflow(&mut area, &buffer, self.line);
            window.redraw();
            let _ = toggle.take_focus();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_details_only_and_bounded_copy_failure() {
        let original = "Ścieżka próbna.wav\n@20 & 50%\nSecond line";
        let mut commands = Vec::new();
        let report = Report {
            details: Some(original.into()),
            ..Report::default()
        };
        report.prepare(&mut vec![]).unwrap();
        assert!(commands.is_empty());
        for ok in [true, false] {
            let feedback = copy_label(report.details.as_ref().unwrap(), |s| {
                commands.push(s.to_owned());
                ok
            });
            assert_eq!(feedback, if ok { "Copy sent" } else { "Copy failed" });
        }
        assert_eq!(commands, [original, original]);
        for invalid in ["", " ", "name\0suffix"] {
            let report = Report {
                details: Some(invalid.into()),
                ..Report::default()
            };
            assert_eq!(report.prepare(&mut vec![]), Err(Error::InvalidRequest));
        }
    }
}
