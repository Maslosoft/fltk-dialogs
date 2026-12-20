use crate::{
    Content, Dialog, Error, Style, content,
    diagnostics::{Disclosure, Report},
    field::Field,
    lifetime::{self, Active, Completion},
    row::{self, Row},
};
use fltk::{
    app, draw,
    enums::{Event, FrameType, Key},
    frame::Frame,
    prelude::*,
    text::{TextBuffer, TextDisplay},
    window::Window,
};

const PAD: i32 = 16;
const HEAD: i32 = 46;
pub(super) use crate::row::Control;
pub(super) struct Spec {
    pub title: String,
    pub message: Content,
    pub style: Style,
    pub controls: Vec<Control>,
}

#[derive(Clone, Copy)]
pub(super) struct Layout {
    w: i32,
    h: i32,
    min_w: i32,
    min_h: i32,
}
pub(super) type WorkArea = (i32, i32, i32, i32);
pub(super) fn place(
    (left, top, width, height): WorkArea,
    (x, y): (i32, i32),
    layout: Layout,
) -> (i32, i32, i32, i32) {
    let w = layout.w.clamp(layout.min_w, (width - 48).max(layout.min_w));
    let h = layout
        .h
        .clamp(layout.min_h, (height - 88).max(layout.min_h));
    let x = x.clamp(left + 8, (left + width - w - 8).max(left + 8));
    let y = y.clamp(top + 36, (top + height - h - 12).max(top + 36));
    (x, y, w, h)
}

impl Layout {
    pub fn refit(mut self, mut window: Window, work: WorkArea) {
        self.w = window.w();
        self.h = window.h();
        let (x, y, w, h) = place(work, (window.x(), window.y()), self);
        window.resize(x, y, w, h);
    }
}
fn measure(
    area: (i32, i32),
    line: i32,
    title: i32,
    body: &[i32],
    row: (i32, i32),
) -> Result<Layout, Error> {
    let max_w = area.0 - 48;
    let max_h = area.1 - 88;
    let (button_w, foot) = row;
    let min_h = HEAD + foot + line + 16;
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
        .saturating_add(HEAD + foot + 16)
        .clamp(min_h, max_h.min(680).max(min_h));
    Ok(Layout { w, h, min_w, min_h })
}

fn valid(title: &str, message: &str, label: &str, size: i32) -> bool {
    (10..=24).contains(&size)
        && [title, message, label]
            .iter()
            .all(|s| !s.trim().is_empty() && !s.contains('\0'))
}

// Text displays and fields keep native selection, caret and editing. Paint
// a local focus border after the native draw, including on read-only text.
pub(super) fn focus_border(widget: &mut impl WidgetBase, style: Style) {
    widget.super_handle_first(false);
    widget.handle(|w, event| {
        if matches!(event, Event::Focus | Event::Unfocus) {
            w.redraw();
        }
        false
    });
    widget.draw(move |w| {
        if w.has_focus() {
            draw::draw_rect_with_color(w.x(), w.y(), w.w(), w.h(), style.focus);
        }
    });
}

pub(super) fn show(owner: &Window, spec: Spec, done: Completion) -> Result<Dialog, Error> {
    present(Some(owner), spec, None, Report::default(), done)
}

pub(super) fn present(
    owner: Option<&Window>,
    spec: Spec,
    field: Option<Field>,
    report: Report,
    done: Completion,
) -> Result<Dialog, Error> {
    let ticket = lifetime::prepare(owner)?;
    let Spec {
        title,
        message,
        style,
        mut controls,
    } = spec;
    let Content {
        text: message,
        inset,
        image,
    } = message;
    if image
        .as_ref()
        .is_some_and(|im| im.was_deleted() || im.w() <= 0 || im.h() <= 0)
    {
        return Err(Error::InvalidRequest);
    }
    report.prepare(&mut controls)?;
    if controls
        .iter()
        .any(|c| !valid(&title, &message, &c.label, style.size))
    {
        return Err(Error::InvalidRequest);
    }
    let previous = owner.and_then(|o| {
        app::focus()
            .filter(|w| w.inside(o))
            .map(|w| w.as_base_widget())
    });
    let work = app::screen_work_area(owner.map_or(0, |o| o.screen_num()));
    let (_, _, work_w, work_h) = work;
    let before = (draw::font(), draw::size());
    draw::set_font(style.font, style.size + 3);
    let caption = report.title(&title);
    let title_w = (draw::width(&caption).ceil() as i32)
        .saturating_add(if report.severity.is_some() { 32 } else { 0 });
    draw::set_font(row::button_font(style.font), style.size);
    let row = Row::measure(
        controls,
        (work_w - 48 - 2 * PAD).min(960),
        draw::height(),
        |s| draw::width(s).ceil() as i32,
    );
    draw::set_font(style.font, style.size);
    let line = draw::height();
    let field_h = if field.is_some() {
        Field::height(line)
    } else {
        0
    };
    let layout = row.and_then(|row| {
        let foot = row.height + 30 + field_h;
        let (title_w, picture) = if let Some(im) = image.as_ref() {
            let room = work_h - 88 - HEAD - foot - line - 16;
            if room < 12 {
                return Err(Error::NoSpace);
            }
            (
                title_w.max(im.w().min(640)),
                im.h().min(180).min(room - 10) + 10,
            )
        } else {
            (title_w, 0)
        };
        let measure_text = |text: &str| {
            measure(
                (work_w, work_h),
                line,
                title_w,
                &text
                    .split('\n')
                    .map(|s| draw::width(s).ceil() as i32)
                    .collect::<Vec<_>>(),
                (row.width, foot + picture),
            )
        };
        let compact = measure_text(&message)?;
        let expanded = if let Some(extra) = &report.details {
            measure_text(&format!("{message}\n\n{extra}"))?
        } else {
            compact
        };
        Ok((compact, expanded, row, foot, picture))
    });
    draw::set_font(before.0, before.1);
    let (layout, expanded, row, foot, picture) = layout?;
    let (left, top, width, height) = owner.map_or(work, |o| (o.x(), o.y(), o.w(), o.h()));
    let center = (left + (width - layout.w) / 2, top + (height - layout.h) / 2);
    let (x, y, w, h) = place(work, center, layout);
    let mut window = Window::new(x, y, w, h, title.as_str());
    window.set_color(style.surface);
    window.make_modal(true);
    // Align with the native text display’s inner left margin.
    let mut heading = Frame::new(PAD + 3, 0, w - 2 * PAD - 3, HEAD, None);
    report.heading(&mut heading, caption, style);
    if let Some(image) = image {
        content::illustration(image, PAD, HEAD, w - 2 * PAD, picture - 10);
    }
    let top = HEAD + picture;
    let mut body = TextDisplay::new(PAD, top, w - 2 * PAD, h - top - foot - 10, None);
    let mut buffer = TextBuffer::default();
    buffer.set_text(&message);
    body.set_buffer(buffer.clone());
    body.set_frame(FrameType::FlatBox);
    focus_border(&mut body, style);
    body.set_color(if inset { style.field } else { style.surface });
    body.set_selection_color(style.accent);
    body.set_text_color(style.text);
    body.set_text_font(style.font);
    body.set_text_size(style.size);
    body.set_scrollbar_size(14);
    content::watch(&mut body, &buffer, line);
    let (mut buttons, mut button) = row.build(ticket, style, w - PAD, h - foot + field_h + 14);
    if let Some(details) = report.details {
        Disclosure {
            ticket,
            style,
            line,
            collapsed: layout,
            expanded,
            summary: message,
            details,
        }
        .attach(&mut buttons, body.clone(), buffer.clone());
    }
    let mut buffers = vec![buffer.clone()];
    let mut input = field.map(|field| {
        let (input, hint) = field.build(
            ticket,
            style,
            (PAD, h - foot, w - 2 * PAD, field_h),
            &mut button,
        );
        buffers.push(hint);
        input
    });
    window.end();
    window.resizable(&body);
    row::anchor(&mut window, &buttons, style);
    window.size_range(layout.min_w, layout.min_h, 0, 0);
    window.set_callback(move |_| ticket.dismiss());
    window.super_handle_first(false);
    let mut message_area = body.clone();
    let mut focus_ring = buttons
        .iter()
        .map(|b| b.as_base_widget())
        .collect::<Vec<_>>();
    focus_ring.push(body.as_base_widget());
    let edit = input.clone();
    if let Some(field) = &input {
        focus_ring.push(field.as_base_widget());
    }
    let mut submit = button.clone();
    window.handle(move |_, event| {
        if event != Event::KeyDown {
            return false;
        }
        match app::event_key() {
            Key::Escape => ticket.dismiss(),
            Key::Enter | Key::KPEnter => {
                if edit.as_ref().is_some_and(|field| field.has_focus()) {
                    submit.do_callback();
                } else if let Some(b) = buttons.iter().find(|b| b.has_focus()) {
                    b.clone().do_callback();
                }
            }
            Key::Tab => {
                let count = focus_ring.len();
                let i = focus_ring
                    .iter()
                    .position(|w| w.has_focus())
                    .unwrap_or_default();
                for step in 1..=count {
                    let next = if app::is_event_shift() {
                        (i + count - step) % count
                    } else {
                        (i + step) % count
                    };
                    let target = &mut focus_ring[next];
                    if target.visible_r() && target.active_r() && target.take_focus().is_ok() {
                        break;
                    }
                }
            }
            _ if edit.as_ref().is_some_and(|field| field.has_focus()) => return false,
            Key::End if !message_area.scrollbar_align().is_empty() => {
                message_area.scroll(message_area.count_lines(0, buffer.length(), true) + 1, 0)
            }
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
            owner: owner.cloned(),
            previous,
            buffers,
            layout,
            work,
            done,
        },
    );
    if let Some(field) = &mut input {
        let _ = field.take_focus();
        let _ = field.set_position(field.value().len() as i32);
        let _ = field.set_mark(0);
    } else {
        let _ = button.take_focus();
    }
    Ok(ticket)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn placement_tracks_smaller_or_offset_work_areas() {
        let layout = measure((1920, 1080), 17, 320, &[4500; 90], (340, 70)).unwrap();
        for area in [
            (0, 0, 1920, 1040),
            (-1280, 45, 1280, 680),
            (120, 60, 960, 520),
            (0, 0, 640, 360),
        ] {
            let (x, y, w, h) = place(area, (1600, -300), layout);
            assert!(
                x >= area.0
                    && y >= area.1 + 36
                    && x + w < area.0 + area.2
                    && y + h < area.1 + area.3
            );
            assert!(w >= layout.min_w && h >= layout.min_h);
        }
    }
    #[test]
    fn sizing_preserves_actions_on_small_screens() {
        for area in [(640, 360), (1024, 720), (1920, 1080)] {
            let short = measure(area, 18, 42, &[72], (100, 64)).unwrap();
            let long = measure(area, 18, 82, &[2400; 120], (100, 64)).unwrap();
            assert!(short.h < long.h && short.w <= long.w);
            assert!(long.h <= area.1 - 88 && long.w <= area.0 - 48);
            assert!(long.h >= long.min_h && long.w >= long.min_w);
        }
        assert!(matches!(
            measure((250, 120), 15, 52, &[30], (100, 64)),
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
