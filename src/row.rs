//! Text and role travel with their action. Geometry never determines consent.
use crate::{Dialog, Error, Outcome, Style, lifetime, question::Role};
use fltk::{button::Button, draw, enums::FrameType, prelude::*};

pub(super) struct Control {
    pub label: String,
    pub role: Role,
    pub initial: bool,
}
pub(super) struct Row {
    pub width: i32,
    pub height: i32,
    buttons: Vec<(Control, Vec<String>, i32)>,
}
const GAP: i32 = 8;

fn wrap(text: &str, limit: i32, width: &impl Fn(&str) -> i32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for ch in paragraph.chars() {
            line.push(ch);
            if width(&line) > limit && line.len() > ch.len_utf8() {
                line.pop();
                lines.push(std::mem::take(&mut line));
                line.push(ch);
            }
        }
        lines.push(line);
    }
    lines
}

impl Row {
    pub fn measure(
        controls: Vec<Control>,
        max: i32,
        line: i32,
        width: impl Fn(&str) -> i32,
    ) -> Result<Self, Error> {
        let count = controls.len() as i32;
        let space = max - GAP * (count - 1);
        if count == 0 || space < count * 80 {
            return Err(Error::NoSpace);
        }
        let mut total = GAP * (count - 1);
        let mut height = 34;
        let mut buttons = Vec::new();
        for control in controls {
            let limit = space / count;
            let lines = wrap(&control.label, limit - 28, &width);
            let w =
                (lines.iter().map(|s| width(s)).max().unwrap_or_default() + 28).max(limit.min(100));
            if w > limit {
                return Err(Error::NoSpace);
            }
            total += w;
            height = height.max(line.saturating_mul(lines.len() as i32).saturating_add(16));
            buttons.push((control, lines, w));
        }
        Ok(Self {
            width: total,
            height,
            buttons,
        })
    }
    pub fn build(
        self,
        ticket: Dialog,
        style: Style,
        right: i32,
        top: i32,
    ) -> (Vec<Button>, Button) {
        let mut buttons = Vec::new();
        let mut initial = None;
        let mut x = right - self.width;
        for (key, (control, lines, w)) in self.buttons.into_iter().enumerate() {
            let mut button = Button::new(x, top, w, self.height, None);
            // FLTK treats unescaped ampersands as activation shortcuts even
            // when the label is drawn by hand.
            button.set_label(&control.label.replace('&', "&&"));
            button.set_frame(FrameType::FlatBox);
            button.set_color(style.surface);
            button.set_visible_focus();
            button.draw(move |b| draw_action(b, &lines, control.role, style));
            button.set_callback(move |_| lifetime::finish(ticket, Outcome::Accepted(key)));
            if control.initial {
                initial = Some(button.clone())
            }
            buttons.push(button);
            x += w + GAP;
        }
        (buttons, initial.expect("validated safe action"))
    }
}
pub(super) fn draw_action(b: &Button, lines: &[String], role: Role, style: Style) {
    let (x, y, w, h) = (b.x(), b.y(), b.w(), b.h());
    let (background, ink) = match role {
        Role::Destructive => (style.field, style.danger),
        Role::Cancel => (style.field, style.text),
        Role::Regular => (style.accent, style.on_accent),
    };
    draw::draw_rect_fill(x, y, w, h, style.surface);
    draw::draw_rect_fill(
        x + 3,
        y + 3,
        w - 6,
        h - 6,
        if b.value() { style.focus } else { background },
    );
    if role == Role::Destructive {
        draw::draw_rect_with_color(x + 3, y + 3, w - 6, h - 6, style.danger);
    }
    if b.has_focus() {
        draw::draw_rect_with_color(x, y, w, h, style.focus);
        draw::draw_rect_with_color(x + 1, y + 1, w - 2, h - 2, style.focus);
    }
    draw::set_font(style.font, style.size);
    draw::set_draw_color(if b.value() { style.on_accent } else { ink });
    let step = draw::height();
    let mut baseline = y + (h - step * lines.len() as i32) / 2 + step - draw::descent();
    for line in lines {
        draw::draw_text(
            line,
            x + (w - draw::width(line).ceil() as i32) / 2,
            baseline,
        );
        baseline += step;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_unicode_labels_keep_all_characters_and_stay_inside_the_row() {
        let text = "Bardzo długa etykieta @ & % ".repeat(3);
        let controls = (0..2)
            .map(|i| Control {
                label: text.clone(),
                role: Role::Regular,
                initial: i == 0,
            })
            .collect();
        let row = Row::measure(controls, 420, 17, |s| s.chars().count() as i32 * 8).unwrap();
        assert!(row.width <= 420 && row.height > 34);
        assert!(
            row.buttons
                .iter()
                .all(|(_, lines, _)| lines.join("") == text)
        );
    }
}
