//! Text and role travel with their action. Geometry never determines consent.
use crate::{Dialog, Error, Outcome, Style, lifetime, question::Role};
use fltk::{
    button::Button,
    draw,
    enums::{Color, Font, FrameType},
    prelude::*,
    window::Window,
};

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
            let (background, ink) = colors(control.role, style);
            button.set_color(background);
            button.set_label_color(ink);
            button.set_label_size(style.size);
            button.set_label_font(button_font(style.font));
            button.set_visible_focus();
            button.draw(move |b| draw_action(b, &lines, style));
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
/// Measure and draw with the very same bold face.
pub(super) fn button_font(font: Font) -> Font {
    match font {
        Font::Courier | Font::CourierBold => Font::CourierBold,
        Font::CourierItalic | Font::CourierBoldItalic => Font::CourierBoldItalic,
        Font::Times | Font::TimesBold => Font::TimesBold,
        Font::TimesItalic | Font::TimesBoldItalic => Font::TimesBoldItalic,
        Font::HelveticaItalic | Font::HelveticaBoldItalic => Font::HelveticaBoldItalic,
        Font::Screen | Font::ScreenBold => Font::ScreenBold,
        _ => Font::HelveticaBold,
    }
}

// FLTK scales children horizontally with the resizable body, including
// buttons below it. Restore measured widths and the original right offsets
// on every resize. Hidden disclosure actions keep their reserved positions.
pub(super) fn anchor(window: &mut Window, buttons: &[Button], style: Style) {
    let mut anchors = buttons
        .iter()
        .map(|b| {
            (
                b.clone(),
                window.w() - b.x(),
                window.h() - b.y(),
                b.w(),
                b.h(),
            )
        })
        .collect::<Vec<_>>();
    let footer = window.h() - buttons[0].y() + 14;
    let rule = Color::color_average(style.surface, style.text, 0.81);
    window.draw(move |win| {
        draw::draw_rect_fill(0, win.h() - footer, win.w(), 1, rule);
    });
    window.resize_callback(move |win, _, _, w, h| {
        for (button, right, bottom, bw, bh) in &mut anchors {
            button.resize(w - *right, h - *bottom, *bw, *bh);
        }
        win.redraw();
    });
}

fn colors(role: Role, style: Style) -> (Color, Color) {
    match role {
        Role::Destructive => (style.danger_fill, style.on_accent),
        Role::Cancel => (style.field, style.text),
        Role::Regular => (style.accent, style.on_accent),
    }
}

pub(super) fn draw_action(b: &Button, lines: &[String], style: Style) {
    let (x, y, w, h) = (b.x(), b.y(), b.w(), b.h());
    let background = if b.value() {
        Color::color_average(b.color(), b.label_color(), 0.82)
    } else {
        b.color()
    };
    draw::draw_rect_fill(x, y, w, h, style.surface);
    draw::draw_rbox(x + 3, y + 3, w - 6, h - 6, 3, true, background);
    if b.has_focus() {
        draw::draw_rect_with_color(x, y, w, h, style.focus);
        draw::draw_rect_with_color(x + 1, y + 1, w - 2, h - 2, style.focus);
    }
    draw::set_font(b.label_font(), b.label_size());
    draw::set_draw_color(b.label_color());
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
    fn button_colors_follow_roles_in_both_palettes() {
        for style in [Style::light(), Style::dark()] {
            assert_eq!(colors(Role::Regular, style), (style.accent, Color::White));
            assert_eq!(
                colors(Role::Destructive, style),
                (style.danger_fill, Color::White)
            );
            assert_eq!(colors(Role::Cancel, style), (style.field, style.text));
            assert_ne!(style.danger_fill, style.accent);
        }
        assert_eq!(button_font(Font::Helvetica), Font::HelveticaBold);
        assert_eq!(button_font(Font::TimesItalic), Font::TimesBoldItalic);
        assert_eq!(button_font(Font::CourierBold), Font::CourierBold);
    }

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
