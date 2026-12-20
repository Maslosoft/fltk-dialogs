# Dialog examples

Run the [gallery](gallery.rs) from the crate root with a desktop available.
All samples use in-memory data. The screenshots show the client area on
Windows at 100% scale. Fonts and window controls can vary by platform.

```sh
cargo run --example gallery
```

## Messages

**Light** opens a short selectable message. Choose **Follow up** and
acknowledge the first notice to open a second from the callback.

![Light notice with three items ready and Close focused](screenshots/notice.png)
![Next step notice opened by the first callback](screenshots/follow-up.png)

**Dark report** uses `Content::report`. Resize the dialog and press End to
reach the last reading. **Image with caption** uses `Content::image` with
a small chart drawn from embedded SVG data.

![Dark measurement report scrolled to its last line](screenshots/report.png)
![Bar chart with a caption identifying the highest reading](screenshots/image.png)

## Choices

**Confirmation** offers a destructive action and a safe default.
**Three actions** distinguishes keeping, discarding and canceling.
Press Enter without moving focus to cancel either question.

![Remove entry question with Cancel focused](screenshots/confirmation.png)
![Dark question with Keep draft, Discard and the focused Cancel button](screenshots/three-actions.png)

**Limited choices** omits the unavailable action.

![Review with just Choose another and Cancel](screenshots/limited-choices.png)

**Two approvals** asks a second question only after **Replace**.
Cancel either step to leave the sample alone.

![First approval with Replace, Choose another and Cancel](screenshots/approval.png)
![Second approval asking whether to remove optional tags](screenshots/second-approval.png)

**Review pair** asks about a different sample each time. Choose
**Include** to advance. The callback tracks the sample by its ID.

![First of two questions asking which samples to include](screenshots/pair-first.png)
![Second sample with the same action labels](screenshots/pair-second.png)

## Fields

**Text input** selects the initial value. Submit more than 12 characters
to see the inline hint, then edit the draft and submit again.

![Text prompt with its initial value selected](screenshots/input.png)
![Text prompt retaining the draft and explaining the 12-character limit](screenshots/validation.png)

**Masked input** demonstrates an empty secret field. Use synthetic data
only. Masking hides the display while the value remains in memory.

![Empty masked input with focus in the field](screenshots/masked.png)

## Diagnostics

**Warning** supplies its own icon. **Show details** reveals a short report
and **Copy details**. Only use the latter to replace your clipboard.

![Warning with a supplied symbol and Show details](screenshots/warning.png)
![Expanded warning showing a Unicode filename and literal punctuation](screenshots/details.png)

**Error** uses a fallback symbol and a multiline label. Expand the details,
narrow the window and press End. The last line and all actions stay reachable.

![Error with a fallback symbol and a two-line Close label](screenshots/error.png)
![Narrow expanded error at the end of a long unbroken string](screenshots/error-narrow.png)

## Standalone mode

Run the gallery with `--standalone` for one acknowledgment before the
normal event loop starts.

```sh
cargo run --example gallery -- --standalone
```

![Standalone acknowledgment without an owner](screenshots/standalone.png)

## Stock FLTK baseline

The [baseline](baseline.rs) opens FLTK's built-in **Information**,
**Warning** and **Question** dialogs for comparison. All three are
simulations. The question reports the selected choice in the parent window.

```sh
cargo run --example baseline
```

![Stock FLTK information message](screenshots/baseline-information.png)
![Stock FLTK warning with a Unicode filename](screenshots/baseline-warning.png)
![Stock FLTK question with Discard focused](screenshots/baseline-question.png)

See the [library README](../README.md#usage) for code you can use in your own application.
