# fltk-dialogs

A Rust library in development for applications using [fltk-rs](https://github.com/fltk-rs/fltk-rs). See [usage examples](#usage) for notices, questions and text prompts.

Use `Notice::new(title, message, acknowledgment).show(&owner, callback)`
on the FLTK thread. Messages are selectable and scroll inside a resizable
window. The application keeps its existing event loop. Input to the other
application windows is modal. The callback receives `Outcome::Accepted(())`
or `Outcome::Dismissed` after retirement. A rejected request returns an
error without invoking the callback. Keep the optional ticket to dismiss a
dialog before hiding its owner. See the [gallery](examples/gallery.rs).

Use `Question::new` with typed `Action` IDs for two or three choices. Supply
one cancel action and a safe initial focus ID. Destructive actions use a
separate outline. The result carries the chosen ID even when labels repeat.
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
Filter sensitive text first. FLTK reports format availability but gives
no write acknowledgment. The button displays **Copy sent** or **Copy
failed**. The report remains selectable. Embedded NUL in displayed text
is rejected before presentation.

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

### Information and diagnostics

```no_run
use fltk::{app, prelude::*, window::Window};
use fltk_dialogs::{Notice, Severity, Style};

let app = app::App::default();
let mut owner = Window::new(80, 80, 480, 260, "Examples");
owner.end();
owner.show();
Notice::new("Results", "Two entries need attention.", "Close")
    .severity(Severity::Warning)
    .details("Rows 4 and 7 are missing labels.")
    .style(Style::dark())
    .show(&owner, |_| println!("Review closed")).unwrap();
app.run().unwrap();
```

Omit `.severity(...)`, `.details(...)` and `.style(...)` for a plain,
light notice. Use `Severity::Error` to identify a failure.

### Two or three choices

```rust
use fltk_dialogs::{Action, Dialog, Error, Outcome, Question};

#[derive(PartialEq, Eq)]
enum Choice { Save, Discard, Cancel }

fn review(owner: &fltk::window::Window) -> Result<Dialog, Error> {
    use Choice::*;
    Question::new("Review draft", "Save this draft?", [
        Action::new(Save, "Save"),
        Action::destructive(Discard, "Discard"),
        Action::cancel(Cancel, "Cancel"),
    ], Cancel).show(owner, |answer| match answer {
        Outcome::Accepted(Save) => println!("Save requested"),
        Outcome::Accepted(Discard) => println!("Discard requested"),
        Outcome::Accepted(Cancel) | Outcome::Dismissed => {}
    })
}
```

Remove the Save action when only Discard and Cancel are available.

### Validated or masked text

```rust
use fltk_dialogs::{Dialog, Error, Outcome, TextPrompt};

fn ask(owner: &fltk::window::Window, mask: bool) -> Result<Dialog, Error> {
    let prompt = TextPrompt::new("Sample", "Enter a short code", "Use", "Cancel")
        .validate(|s| match s.chars().count() {
            1..=8 => Ok(()),
            _ => Err("Use 1 to 8 characters.".into()),
        });
    let prompt = if mask { prompt.masked() } else { prompt.initial("ABC") };
    prompt.show(owner, |answer| {
        if let Outcome::Accepted(_) = answer { println!("Code accepted"); }
    })
}
```

### Standalone acknowledgment

Only use this form at a quiet startup or shutdown boundary.

```no_run
use fltk_dialogs::{Notice, Outcome};

let _app = fltk::app::App::default();
let result = Notice::new("Summary", "The check finished.", "Done")
    .show_standalone().unwrap();
if result == Outcome::Dismissed { println!("Dismissed"); }
```

## Run the examples

```sh
cargo run --example gallery
cargo run --example gallery -- --standalone
cargo test --test desktop -- --ignored --nocapture
```

The desktop check opens synthetic windows. The default tests run without
a display. The [baseline example](examples/baseline.rs) keeps the original
stock controls for comparison.

## Run the baseline

Use a graphical desktop with Rust through rustup. The [toolchain file](rust-toolchain.toml) selects Rust 1.100.1, rustfmt and Clippy. The package uses edition 2024 and declares Rust 1.100 as its minimum. The build uses FLTK from source.

- On Windows x64, use a Visual Studio developer shell with MSVC C++ tools, a Windows SDK and CMake 3.28 or newer.
- On Linux, use a C++ compiler, CMake 3.28 or newer, Make, pkg-config, X11, Xft, fontconfig, FreeType and Pango development libraries. See the [Ubuntu package list](.github/workflows/check.yml).

```sh
cargo run --example baseline
```

Click **Information**, **Warning** or **Question**. The question reports your choice in the parent window. It never writes a file. It runs independently of any host application.

## Build with a host application

The package is `fltk-dialogs` and the Rust import is `fltk_dialogs`. A consumer can depend on a local checkout. For a manifest next to the library directory use this entry under `[dependencies]`.

```toml
fltk-dialogs = { path = "fltk-dialogs" }
```

The path is relative to the **consumer manifest**. For Audio Editor use the [nested checkout guide](docs/integration.md) instead. Cargo reads the working tree on every build. Git records a specific library revision when the parent project needs a reproducible checkout.

On Linux, run `bash scripts/check-consumer.sh` with Python 3 and GNU tools to exercise a temporary consumer. It checks GUI gating, workspace isolation and two consecutive builds that differ only by a local source edit. It never opens the editor.

## Contribute

Start from the [stage index](docs/instructions/README.md). Each stage pairs a library change with a real application flow. The first replaces the editor's Help message so you can inspect a long dialog before moving to destructive choices. The [behavior contract](docs/dialog-contract.md) covers button identity, keyboard behavior, theming, lifetime and failure.

For standalone contributions, follow [AGENTS.md](AGENTS.md). The library builds and runs its checks independently. Application access is only needed for the paired integration work.

## Distribution

The package is unpublished. The owner has yet to select a distribution license. Keep `publish = false` until that decision and a release review. See the [release checklist](docs/integration.md#before-a-release) for the name check and packaging boundary.
