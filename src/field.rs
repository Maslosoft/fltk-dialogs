use crate::{
    Content, Dialog, Error, Outcome, Style, content, lifetime,
    presentation::{self, Control, Spec},
    question::Role,
};
use fltk::{
    button::Button,
    enums::{CallbackTrigger, FrameType},
    input::{Input, InputType},
    prelude::*,
    text::{TextBuffer, TextDisplay},
    window::Window,
};
use std::{cell::Cell, rc::Rc};

type Validator = Box<dyn Fn(&str) -> Result<(), String>>;

/// A single-line value with a label, submit action and cancel action.
/// An accepted empty string is distinct from dismissal.
pub struct TextPrompt {
    spec: Spec,
    field: Field,
}
pub(super) struct Field {
    initial: String,
    validate: Option<Validator>,
    masked: bool,
    value: Rc<Cell<Option<String>>>,
}

impl TextPrompt {
    /// Provide a descriptive label, including any instructions or units.
    pub fn new(
        title: impl Into<String>,
        label: impl Into<Content>,
        submit: impl Into<String>,
        cancel: impl Into<String>,
    ) -> Self {
        Self {
            spec: Spec {
                title: title.into(),
                message: label.into(),
                style: Style::light(),
                controls: vec![
                    Control {
                        label: submit.into(),
                        role: Role::Regular,
                        initial: true,
                    },
                    Control {
                        label: cancel.into(),
                        role: Role::Cancel,
                        initial: false,
                    },
                ],
            },
            field: Field {
                initial: String::new(),
                masked: false,
                validate: None,
                value: Rc::new(Cell::new(None)),
            },
        }
    }

    /// Initially select this value for editing.
    pub fn initial(mut self, text: impl Into<String>) -> Self {
        self.field.initial = text.into();
        self
    }

    /// Validate on submission. Supply a quick, pure check. Return a short
    /// correction hint on failure. Never include sensitive data in the hint.
    pub fn validate(mut self, check: impl Fn(&str) -> Result<(), String> + 'static) -> Self {
        self.field.validate = Some(Box::new(check));
        self
    }

    /// Use FLTK secret-input rendering and a fixed validation error.
    /// This hides the rendered value. Plaintext is still present in toolkit
    /// buffers, memory, validators and the accepted result. There is no
    /// zeroization or guarantee against input monitoring.
    pub fn masked(mut self) -> Self {
        self.field.masked = true;
        self
    }

    /// Override this dialog's appearance.
    pub fn style(mut self, style: Style) -> Self {
        self.spec.style = style;
        self
    }

    /// Present with keyboard focus in the field. Enter in the field submits,
    /// Cancel or Escape dismisses, and a failed check keeps the draft open.
    pub fn show(
        self,
        owner: &Window,
        done: impl FnOnce(Outcome<String>) + 'static,
    ) -> Result<Dialog, Error> {
        if !single_line(&self.field.initial) {
            return Err(Error::InvalidRequest);
        }
        let value = self.field.value.clone();
        presentation::present(
            Some(owner),
            self.spec,
            Some(self.field),
            Default::default(),
            Box::new(move |result| done(resolve(result, &value))),
        )
    }
}

fn resolve(result: Outcome<usize>, value: &Cell<Option<String>>) -> Outcome<String> {
    match (result, value.take()) {
        (Outcome::Accepted(_), Some(draft)) => Outcome::Accepted(draft),
        _ => Outcome::Dismissed,
    }
}

fn single_line(text: &str) -> bool {
    !text.contains(['\0', '\n', '\r'])
}
impl Field {
    fn check(&self, draft: &str) -> Result<(), String> {
        if !single_line(draft) {
            return Err("Enter a single line.".into());
        }
        if let Some(validate) = &self.validate
            && let Err(hint) = validate(draft)
        {
            if self.masked || hint.trim().is_empty() || hint.contains('\0') {
                return Err("Check the value and try again.".into());
            }
            return Err(hint);
        }
        Ok(())
    }

    pub fn height(line: i32) -> i32 {
        3 * line + 42
    }

    pub fn build(
        self,
        ticket: Dialog,
        style: Style,
        bounds: (i32, i32, i32, i32),
        submit: &mut Button,
    ) -> (Input, TextBuffer) {
        let (x, y, w, h) = bounds;
        let line = (h - 42) / 3;
        let field_h = line + 16;
        let mut input = Input::new(x, y + 8, w, field_h, None);
        if self.masked {
            input.set_type(InputType::Secret);
        }
        input.set_frame(FrameType::BorderBox);
        presentation::focus_border(&mut input, style);
        input.set_text_font(style.font);
        input.set_text_size(style.size);
        input.set_color(style.field);
        input.set_text_color(style.text);
        input.set_cursor_color(style.focus);
        input.set_selection_color(style.accent);
        input.set_value(&self.initial);
        let mut error = TextDisplay::new(x, y + field_h + 14, w, h - field_h - 14, None);
        let buffer = TextBuffer::default();
        error.set_buffer(buffer.clone());
        error.set_frame(FrameType::FlatBox);
        error.set_color(style.surface);
        error.set_text_color(style.danger);
        error.set_text_font(style.font);
        error.set_text_size(style.size);
        error.set_scrollbar_size(12);
        content::watch(&mut error, &buffer, line);
        error.hide();
        let mut clear = error.clone();
        input.set_trigger(CallbackTrigger::Changed);
        input.set_callback(move |_| clear.hide());
        let mut field = input.clone();
        let mut hint = buffer.clone();
        submit.set_callback(move |_| {
            if !ticket.is_open() {
                return;
            }
            let draft = field.value();
            match self.check(&draft) {
                Ok(()) => {
                    self.value.set(Some(draft));
                    lifetime::finish(ticket, Outcome::Accepted(0));
                }
                Err(message) if ticket.is_open() => {
                    hint.set_text(&message);
                    content::reflow(&mut error, &hint, line);
                    error.show();
                    error.scroll(1, 0);
                    let _ = field.take_focus();
                }
                Err(_) => {}
            }
        });
        (input, buffer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_is_a_value_and_cancellation_drops_the_draft() {
        let value = Cell::new(Some(String::new()));
        assert!(resolve(Outcome::Accepted(0), &value) == Outcome::Accepted(String::new()));
        value.set(Some("draft".into()));
        assert!(resolve(Outcome::Dismissed, &value) == Outcome::Dismissed);
        assert!(resolve(Outcome::Accepted(1), &value) == Outcome::Dismissed);
    }

    #[test]
    fn correction_preserves_text_and_never_uses_a_masked_error() {
        let prompt = TextPrompt::new("Test", "Value", "OK", "Back").validate(|text| {
            if text.trim().is_empty() {
                Err("Enter a value".into())
            } else {
                Ok(())
            }
        });
        assert_eq!(prompt.field.check(" "), Err("Enter a value".into()));
        assert_eq!(prompt.field.check(" Łódź "), Ok(()));
        assert!(prompt.field.check("A\0B").is_err());
        assert!(prompt.field.check("A\nB").is_err());
        assert!(
            prompt
                .masked()
                .field
                .check("")
                .is_err_and(|e| e == "Check the value and try again.")
        );
    }
}
