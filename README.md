# fltk-dialogs

Add notices, confirmations and validated text prompts to an existing
[fltk-rs](https://github.com/fltk-rs/fltk-rs) event loop. See the
[code examples](#usage) or [browse the gallery](https://github.com/Maslosoft/fltk-dialogs/blob/master/examples/README.md).

![Light notice with three items ready and Close focused](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/notice.png)
![Dark question with Keep draft, Discard and the focused Cancel button](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/three-actions.png)

## Installation

Add the following dependencies to your application's `Cargo.toml`.
If you already use a compatible version of `fltk`, keep your existing entry.

```toml
[dependencies]
fltk = "1.5.24"
fltk-dialogs = "1.0"
```

Import the crate as `fltk_dialogs`. Building from source requires Rust 1.100
or later and the [native FLTK build tools](#build-requirements).

## Choosing a dialog

Use `Notice::new(title, message, acknowledgment).show(&owner, callback)`
on the FLTK thread. Messages are selectable. They wrap and show a
scrollbar only when the text exceeds the available height.
The application keeps its existing event loop. Input to the other
application windows is modal. The callback receives `Outcome::Accepted(())`
or `Outcome::Dismissed` after retirement. A rejected request returns an
error without invoking the callback. Keep the optional ticket to dismiss a
dialog before hiding its owner. See the [gallery](https://github.com/Maslosoft/fltk-dialogs/blob/master/examples/gallery.rs).

Use `Question::new` with typed `Action` IDs for two or three choices. Supply
one cancel action and a safe initial focus ID. Buttons use bold labels
below a divider. A destructive action has its own fill color.
The result carries the chosen ID even when labels repeat.
Closing the window never confirms an action. Try **Three actions** in the
gallery to see independent keep, discard and cancel results.

Use `TextPrompt::new(title, label, submit, cancel)` with optional
`.initial(...)` and `.validate(...)`. A pure validator returns `Ok(())` or
a short inline correction. Enter submits from the field. An empty string
can be accepted. Cancel, Escape and window close deliver `Outcome::Dismissed`.

`.masked()` uses FLTK secret input and a generic error. It obscures the
display only. Toolkit buffers, the validator and the accepted value can
contain plaintext. The library does not zero memory or prevent input
monitoring. Use synthetic values in the gallery. Never log the result.

Add `.severity(Severity::Warning)` or `.severity(Severity::Error)` to
a notice for a written level and symbol. Optional `.icon_svg(...)` accepts
trusted SVG data. Missing or invalid artwork uses a built-in fallback.
`.details(text)` makes a report expandable. Use Tab or Shift+Tab and
Enter to toggle it. Home and End reach the top and bottom.

**Copy details** sends only the supplied details, on explicit request.
Filter sensitive text first. **Copy sent** means FLTK received the request.
FLTK supplies no write acknowledgment. On Linux the library skips the text
format check because X11 can reject that check for the application's own
selection. Elsewhere an unavailable text format shows **Copy failed**.
The dialog never reads the clipboard to check a write. The report stays
selectable. Embedded NUL in displayed text is rejected before presentation.

Build the action list from the choices actually available. The gallery's
**Limited choices** omits an unavailable action. **Two approvals** opens
the second question only from the first completion. The caller must track
what each answer permits and check for stale state before acting.

**Review pair** asks twice with the same labels. Capture the identity of
each item in its completion. An old dialog handle cannot dismiss the next
one. Check that the item is still current before applying an answer.

For one startup or shutdown notice, call `Notice::show_standalone()`
after FLTK initialization, before the event loop begins or after it ends.
It returns the outcome directly. No application windows may be visible.
Never call it inside a callback or timer. Stop unrelated event producers
first. During normal operation use `.show(&owner, callback)`.

## Usage

Each example uses a single UI thread. The examples that take `owner`
expect a visible FLTK window and an event loop that keeps running.
A returned `Dialog` is an optional cancellation handle.

### Body content

Pass a string or `Content::text` for text on the dialog background. Use
`Content::report` for an inset reading area. For artwork, pass an FLTK image
and a visible caption to `Content::image` on the UI thread. The dialog owns
a copy. The same choices work for notices, questions and text prompt labels.

![Dark measurement report scrolled to its last line](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/report.png)
![Bar chart with a caption identifying the highest reading](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/image.png)

```rust
use fltk::{image::SvgImage, window::Window};
use fltk_dialogs::{Content, Dialog, Error, Notice, Style};

fn readings(owner: &Window, lines: &str) -> Result<Dialog, Error> {
    Notice::new("Measurement report", Content::report(lines), "Done")
        .style(Style::dark())
        .show(owner, |_| {})
}

fn preview(owner: &Window, chart: &SvgImage) -> Result<Dialog, Error> {
    let caption = "The third reading is the highest.";
    Notice::new("Five readings", Content::image(chart, caption), "Close")
        .show(owner, |_| {})
}
```

### Information and diagnostics

![Warning with a supplied symbol and Show details](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/warning.png)
![Expanded warning showing a Unicode filename and literal punctuation](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/details.png)

```no_run
use fltk::{app, prelude::*, window::Window};
use fltk_dialogs::{Notice, Severity};

let app = app::App::default();
let mut owner = Window::new(80, 80, 480, 260, "Examples");
owner.end();
owner.show();
let icon = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24">
    <path fill="teal" d="M12 1L23 22H1Z"/>
    <path stroke="white" stroke-width="2" d="M12 8v7m0 2v2"/>
</svg>"#;
let message = "The example is out of date. Refresh it before continuing.";
Notice::new("Check the source", message, "Back")
    .severity(Severity::Warning)
    .icon_svg(icon)
    .details("Ścieżka próbna.wav\n@origin & 50%\nRefresh required")
    .show(&owner, |_| println!("Review closed")).unwrap();
app.run().unwrap();
```

Omit `.severity(...)`, `.icon_svg(...)` and `.details(...)` for a plain,
light notice. Use `Severity::Error` to identify a failure.
Start with `Style::light()` or `Style::dark()` when customizing colors.
`danger_fill` sets the destructive button background. `danger` is used
for errors and validation text. `on_accent` sets the lettering on both
primary and destructive buttons.

### Two or three choices

```rust
use fltk_dialogs::{Action, Dialog, Error, Outcome, Question, Style};

#[derive(PartialEq, Eq)]
enum Choice { Keep, Discard, Cancel }

fn review(owner: &fltk::window::Window) -> Result<Dialog, Error> {
    use Choice::*;
    let message = "What should happen to this imaginary draft?";
    Question::new("Example draft", message, [
        Action::new(Keep, "Keep draft"),
        Action::destructive(Discard, "Discard"),
        Action::cancel(Cancel, "Cancel"),
    ], Cancel)
    .style(Style::dark())
    .show(owner, |answer| match answer {
        Outcome::Accepted(Keep) => println!("Keep requested"),
        Outcome::Accepted(Discard) => println!("Discard requested"),
        Outcome::Accepted(Cancel) | Outcome::Dismissed => {}
    })
}
```

Omit the Keep action when only Discard and Cancel are available. The
gallery's **Confirmation** shows the two-action version.

![Remove entry question with Cancel focused](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/confirmation.png)

### Validated or masked text

![Text prompt with its initial value selected](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/input.png)
![Text prompt retaining the draft and explaining the 12-character limit](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/validation.png)

```rust
use fltk_dialogs::{Dialog, Error, Outcome, Style, TextPrompt};

fn ask(owner: &fltk::window::Window, mask: bool) -> Result<Dialog, Error> {
    let prompt = if mask {
        TextPrompt::new("Masked input", "Synthetic input only", "Try", "Cancel")
            .masked()
            .style(Style::dark())
    } else {
        TextPrompt::new("Label", "Optional label (up to 12 characters)", "Use", "Cancel")
            .initial("Sample")
            .validate(|s| match s.chars().count() {
                0..=12 => Ok(()),
                _ => Err("Use at most 12 characters.".into()),
            })
    };
    prompt.show(owner, |answer| {
        if let Outcome::Accepted(_) = answer { println!("Accepted"); }
    })
}
```

### Standalone acknowledgment

Only use this form at a quiet startup or shutdown boundary.

![Standalone acknowledgment without an owner](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/standalone.png)

```no_run
use fltk_dialogs::{Notice, Outcome};

let _app = fltk::app::App::default();
let result = Notice::new("Standalone", "The sample is ready.", "Acknowledge")
    .show_standalone().unwrap();
if result == Outcome::Dismissed { println!("Dismissed"); }
```

## Run the examples

Run these commands from the root of the [repository](https://github.com/Maslosoft/fltk-dialogs).

```sh
cargo run --example gallery
cargo run --example gallery -- --standalone
cargo test --test desktop -- --ignored --nocapture
```

The desktop check opens synthetic windows. The default tests run without
a display. See the [illustrated examples](https://github.com/Maslosoft/fltk-dialogs/blob/master/examples/README.md) for all
controls. These captures show the Windows client area at 100% scale.

<details>
<summary>More gallery screenshots</summary>

**Follow up** and the empty **Masked input**

![Next step notice opened by the first callback](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/follow-up.png)
![Empty masked input with focus in the field](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/masked.png)

**Error** before and after expanding, narrowing the window and pressing End

![Error with a fallback symbol and a two-line Close label](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/error.png)
![Narrow expanded error at the end of a long unbroken string](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/error-narrow.png)

**Limited choices**

![Review with just Choose another and Cancel](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/limited-choices.png)

**Two approvals**

![First approval with Replace, Choose another and Cancel](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/approval.png)
![Second approval asking whether to remove optional tags](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/second-approval.png)

**Review pair**

![First of two questions asking which samples to include](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/pair-first.png)
![Second sample with the same action labels](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/pair-second.png)

</details>

## Build requirements

Running the examples requires a graphical desktop. The repository’s [toolchain file](https://github.com/Maslosoft/fltk-dialogs/blob/master/rust-toolchain.toml) selects Rust 1.100.1, rustfmt and Clippy. The package uses edition 2024 and declares Rust 1.100 as its minimum. The build uses FLTK from source.

- On Windows x64, use a Visual Studio developer shell with MSVC C++ tools, a Windows SDK and CMake 3.28 or newer.
- On Linux, use a C++ compiler, CMake 3.28 or newer, Make, pkg-config, X11, Xft, fontconfig, FreeType and Pango development libraries. See the [Ubuntu package list](https://github.com/Maslosoft/fltk-dialogs/blob/master/.github/workflows/check.yml).

## Run the baseline

```sh
cargo run --example baseline
```

Click **Information**, **Warning** or **Question**. The question reports your choice in the parent window. It never writes a file. It runs independently of any host application.

<details>
<summary>Stock FLTK dialogs from the baseline example</summary>

![Stock FLTK information message](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/baseline-information.png)
![Stock FLTK warning with a Unicode filename](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/baseline-warning.png)
![Stock FLTK question with Discard focused](https://raw.githubusercontent.com/Maslosoft/fltk-dialogs/master/examples/screenshots/baseline-question.png)

</details>

## Use a local checkout

The package is `fltk-dialogs` and the Rust import is `fltk_dialogs`. A consumer can depend on a local checkout. For a manifest next to the library directory use this entry under `[dependencies]`.

```toml
fltk-dialogs = { path = "fltk-dialogs" }
```

The path is relative to the **consumer manifest**. For a Git submodule, see the [nested checkout guide](https://github.com/Maslosoft/fltk-dialogs/blob/master/docs/integration.md). Cargo reads the working tree on every build. Git records a specific library revision when the parent project needs a reproducible checkout.

On Linux, run `bash scripts/check-consumer.sh` from the repository root with Python 3 and GNU tools to exercise a temporary consumer. It checks GUI gating, workspace isolation and two consecutive builds that differ only by a local source edit. It never opens the editor.

## Contribute

Read the [behavior contract](https://github.com/Maslosoft/fltk-dialogs/blob/master/docs/dialog-contract.md)
and [contributor instructions](https://github.com/Maslosoft/fltk-dialogs/blob/master/AGENTS.md).
The library builds and runs its checks independently.

The default tests need no display. Run the widget checks separately.
On Linux the clipboard test **replaces the clipboard**. Give it a private
X11 display with Xvfb and xauth installed.

```sh
xvfb-run -a cargo test --test desktop -- --ignored --nocapture
xvfb-run -a cargo test --test clipboard -- --ignored --nocapture
```

## License

Published by Maslosoft LLC under the [MIT License](https://github.com/Maslosoft/fltk-dialogs/blob/master/LICENSE).
