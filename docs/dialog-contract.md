# Dialog behavior to implement

This document describes intended behavior. The [stage index](instructions/README.md) tracks the work. Names used in design discussions are proposals until exercised by an example and a consumer.

## One request, one result

The caller supplies text, actions, a parent when available, and optional appearance settings. Give each action a stable identity independent of its text and position. Keep the public API compact enough to show an information dialog with one message and a confirmation with two or three named actions. A localized label or reordered layout must never turn Cancel into Discard.

| Event | Library behavior | Host responsibility |
| --- | --- | --- |
| Valid request | Show the window on the UI thread and return control to the caller | Keep the request and its context alive |
| Initial presentation failure | Return a typed error without later success | Preserve pending work and report safely |
| Explicit enabled action | Return that action once | Check that the original operation is still valid |
| Escape, window close or parent loss | Resolve once with cancellation or dismissal | Abort the pending choice safely |
| Late callback, repeat key or second close | Ignore it after the first terminal event | Reject obsolete identifiers |
| Validation failure | Keep the value, explain the error inline and return focus | Supply the domain rule without performing the operation |

The host owns the event loop. An interaction can be modal while its function returns immediately. Do not start a second application, block the event pump, or wait on a worker from a widget callback. Document whether the toolkit blocks one owner or all windows and test the actual scope. Keep the event loop available for redraws, timers and pending work.

Use one terminal path. Take the completion callback once, retire the pending state, release borrows, disconnect or invalidate handlers and arrange safe widget deletion before invoking arbitrary caller code. Honor the toolkit's deferred destruction rules. A callback may open the next dialog. Do not steal its focus when tidying up the previous one. Avoid strong reference cycles between widgets and callbacks.

Use a callback-based API for the running application. A synchronous convenience entry point can serve a bounded startup or shutdown case if the existing event-loop contract makes that safe. Document its operating conditions. Never spin an unbounded nested wait inside an active editor handler.

## Interaction

- Use an informative title, a short message and explicit verbs. Give destructive actions clear labels and separate them visually. The initial default must be safe. Reserve Enter on a destructive button for deliberate activation with that button focused.
- Tab and Shift+Tab traverse enabled controls. Escape dismisses the active dialog only. Do not pass keys through to playback, close commands or application shortcuts. Keep native editing keys in text fields. Restore prior focus only if the target is still valid.
- Display filenames and user text literally, including `@`, `&`, percent signs, newlines and Unicode. Handle embedded NUL at the toolkit boundary deliberately. Never show an ambiguous, truncated destination for approval.
- Keep an empty accepted input distinct from cancellation. Mask password input. Never emit its contents in logs, examples, reports, debugging output or the details clipboard.
- Keep reports selectable. A details toggle and explicit copy command may expose caller-supplied diagnostic text. Leave sensitive filtering to the caller. Never copy automatically.

## Visual review

Use the host font and palette when supplied. Provide light and dark defaults and a visible focus outline. Use consistent spacing, restrained borders, a clear title hierarchy and a compact action row. A severity icon supplements a text label. Support a caller-provided SVG and a usable fallback without changing process-wide styling.

Plain text shares the window surface. A caller can explicitly request an inset report or a captioned image. Keep the text selectable in every mode. Show a vertical scrollbar only when wrapped text overflows. Recheck after resizing, validation and disclosure changes. Return to the original surface when details collapse.

Separate the action row from the body with a divider. Keep the measured button widths and gaps when resizing. Use the same bold face to measure and draw labels. Primary and destructive buttons use separate fills with a shared label color. A neutral Cancel keeps its visible safe focus.

Measure text with the effective font. Fit the window to the parent's monitor work area. Wrap messages and labels, allow long content to scroll or be selected, keep actions reachable and reposition when the scale changes. Check short and very long text, long unbroken paths, localized buttons, 100%, 150% and 200% scaling. Record what you actually tested.

## Ownership boundary

The crate presents information and returns a user decision. A host decides when to show it, what a choice means, whether a file can be replaced and when to continue a close or save. File pickers, multi-field editors, playback controls, effect panels, progress windows and recovery workflows keep their own lifecycles. Reuse a common prompt inside them only where the lifecycle matches.
