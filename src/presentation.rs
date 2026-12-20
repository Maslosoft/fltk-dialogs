use crate::{
    Dialog, Error, Notice, Outcome, Style,
    lifetime::{self, Active, Completion},
};
use fltk::{
    app,
    button::Button,
    draw,
    enums::{Event, FrameType, Key},
    frame::Frame,
    prelude::*,
    text::{TextBuffer, TextDisplay, WrapMode},
    window::Window,
};

const PAD: i32 = 16;
const HEAD: i32 = 46;
const FOOT: i32 = 64;

struct Layout {
    w: i32,
    h: i32,
    min_w: i32,
    min_h: i32,
    button_w: i32,
}
fn measure(
    area: (i32, i32),
    line: i32,
    title: i32,
    body: &[i32],
    label: i32,
) -> Result<Layout, Error> {
    let max_w = area.0 - 48;
    let max_h = area.1 - 88;
    let min_h = HEAD + FOOT + (2 * line + 12);
    let button_w = label.saturating_add(32).max(100);
    let min_w = 300.max(button_w.saturating_add(2 * PAD));
    if min_h > max_h || min_w > max_w {
        return Err(Error::NoSpace);
    }
    let desired = title
        .max(*body.iter().max().unwrap_or(&0))
        .saturating_add(2 * PAD + 34);
    let w = desired.min(720).clamp(min_w, max_w);
    let usable = w - 2 * PAD - 26;
    let rows = body.iter().fold(0i32, |n, w| {
        n.saturating_add(w.saturating_add(usable - 1) / usable.max(1))
            .saturating_add(i32::from(*w == 0))
    });
    let h = rows
        .saturating_mul(line)
        .saturating_add(HEAD + FOOT + 20)
        .clamp(min_h, max_h.min(680).max(min_h));
    Ok(Layout {
        w,
        h,
        min_w,
        min_h,
        button_w,
    })
}

fn valid(title: &str, message: &str, label: &str, size: i32) -> bool {
    (10..=24).contains(&size)
        && [title, message, label]
            .iter()
            .all(|s| !s.trim().is_empty() && !s.contains('\0'))
}

fn action_button(x: i32, y: i32, w: i32, label: String, style: Style) -> Button {
    let mut button = Button::new(x, y, w, 34, None);
    button.set_label(&label);
    button.set_frame(FrameType::FlatBox);
    button.set_color(style.surface);
    button.set_visible_focus();
    button.draw(move |b| {
        let (x, y, w, h) = (b.x(), b.y(), b.w(), b.h());
        draw::draw_rect_fill(x, y, w, h, style.surface);
        draw::draw_rect_fill(
            x + 3,
            y + 3,
            w - 6,
            h - 6,
            if b.value() { style.focus } else { style.accent },
        );
        if b.has_focus() {
            draw::draw_rect_with_color(x, y, w, h, style.focus);
            draw::draw_rect_with_color(x + 1, y + 1, w - 2, h - 2, style.focus);
        }
        draw::set_font(style.font, style.size);
        draw::set_draw_color(style.on_accent);
        draw::draw_text(
            &label,
            x + (w - draw::width(&label).ceil() as i32) / 2,
            y + (h + draw::height()) / 2 - draw::descent(),
        );
    });
    button
}

pub(super) fn show(owner: &Window, notice: Notice, done: Completion) -> Result<Dialog, Error> {
    let ticket = lifetime::prepare(owner)?;
    let Notice {
        title,
        message,
        label,
        style,
    } = notice;
    if !valid(&title, &message, &label, style.size) {
        return Err(Error::InvalidRequest);
    }
    let previous = app::focus()
        .filter(|w| w.inside(owner))
        .map(|w| w.as_base_widget());
    let (left, top, work_w, work_h) = app::screen_work_area(owner.screen_num());
    let before = (draw::font(), draw::size());
    draw::set_font(style.font, style.size + 3);
    let title_w = draw::width(&title).ceil() as i32;
    draw::set_font(style.font, style.size);
    let layout = measure(
        (work_w, work_h),
        draw::height(),
        title_w,
        &message
            .split('\n')
            .map(|s| draw::width(s).ceil() as i32)
            .collect::<Vec<_>>(),
        draw::width(&label).ceil() as i32,
    );
    draw::set_font(before.0, before.1);
    let Layout {
        w,
        h,
        min_w,
        min_h,
        button_w,
    } = layout?;
    let x = (owner.x() + (owner.w() - w) / 2).clamp(left + 8, left + work_w - w - 8);
    let y = (owner.y() + (owner.h() - h) / 2).clamp(top + 36, top + work_h - h - 12);
    let mut window = Window::new(x, y, w, h, title.as_str());
    window.set_color(style.surface);
    window.make_modal(true);
    let mut heading = Frame::new(PAD, 0, w - 2 * PAD, HEAD, None);
    heading.draw(move |f| {
        draw::push_clip(f.x(), f.y(), f.w(), f.h());
        draw::set_font(style.font, style.size + 3);
        draw::set_draw_color(style.text);
        draw::draw_text(
            &title,
            f.x(),
            f.y() + (f.h() + draw::height()) / 2 - draw::descent(),
        );
        draw::pop_clip();
    });
    let mut body = TextDisplay::new(PAD, HEAD, w - 2 * PAD, h - HEAD - FOOT, None);
    let mut buffer = TextBuffer::default();
    buffer.set_text(&message);
    body.set_buffer(buffer.clone());
    body.set_frame(FrameType::FlatBox);
    body.set_color(style.field);
    body.set_selection_color(style.accent);
    body.set_text_color(style.text);
    body.set_text_font(style.font);
    body.set_text_size(style.size);
    body.set_scrollbar_size(14);
    body.wrap_mode(WrapMode::AtBounds, 0);
    let mut button = action_button(w - PAD - button_w, h - FOOT + 14, button_w, label, style);
    button.set_callback(move |_| lifetime::finish(ticket, Outcome::Accepted(())));
    window.end();
    window.resizable(&body);
    window.size_range(min_w, min_h, 0, 0);
    window.set_callback(move |_| ticket.dismiss());
    window.super_handle_first(false);
    let mut message_area = body.clone();
    let mut action = button.clone();
    let end = buffer.length();
    window.handle(move |_, event| {
        if event != Event::KeyDown {
            return false;
        }
        match app::event_key() {
            Key::Escape => ticket.dismiss(),
            Key::Enter | Key::KPEnter => lifetime::finish(ticket, Outcome::Accepted(())),
            Key::Tab => {
                if action.has_focus() {
                    let _ = message_area.take_focus();
                } else {
                    let _ = action.take_focus();
                }
            }
            Key::End => message_area.scroll(message_area.count_lines(0, end, true) + 1, 0),
            Key::Home => message_area.scroll(1, 0),
            _ => return false,
        }
        true
    });
    window.show();
    if !window.shown() {
        app::delete_widget(window);
        return Err(Error::NotShown);
    }
    lifetime::register(
        ticket,
        Active {
            window,
            owner: owner.clone(),
            previous,
            buffer,
            done,
        },
    );
    let _ = button.take_focus();
    Ok(ticket)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizing_preserves_actions_on_small_screens() {
        for area in [(640, 360), (1024, 720), (1920, 1080)] {
            let short = measure(area, 18, 42, &[72], 48).unwrap();
            let long = measure(area, 18, 82, &[2400; 120], 55).unwrap();
            assert!(short.h < long.h && short.w <= long.w);
            assert!(long.h <= area.1 - 88 && long.w <= area.0 - 48);
            assert!(long.h >= long.min_h && long.w >= long.min_w);
        }
        assert!(matches!(
            measure((250, 120), 15, 52, &[30], 40),
            Err(Error::NoSpace)
        ));
    }
    #[test]
    fn invalid_text_is_never_passed_to_the_native_boundary() {
        assert!(!valid("Test", "left\0right", "Close", 14));
        assert!(!valid("Test", "body", " ", 14));
        assert!(valid("Test", "Ścieżka próbna.wav\n@&%", "Close", 14));
    }
}
