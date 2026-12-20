# Working on fltk-dialogs

Read the [README](README.md), [dialog contract](docs/dialog-contract.md) and the relevant tests before editing. Inspect `git status --short --branch` and the current diff. Preserve work you did not create. Run one requested stage at a time.

## Repository boundaries

- This repository owns the dialog library, its examples, tests and portable documentation. It must build from a standalone clone. Keep application policy, document identifiers, audio, disk writes, credentials and app-specific adapters in the host.
- For a paired task, read the [execution instructions](docs/instructions/EXECUTION.md) and [integration guide](docs/integration.md). Check both Git roots and both sets of local instructions. Run Git commands from the intended root. A parent directory is not automatically a host you may edit.
- Keep host code, screenshots, logs, internal URLs, media and customer paths out of this project. Reproduce bugs here with synthetic examples. Store application evidence in the application repository.
- Do not silently change a branch, replace an existing clone, commit, push, publish or update a submodule pin outside the task's authorization.

## Rust and FLTK

- Use the declared Rust edition, compiler policy and existing FLTK configuration. Check version-sensitive APIs in the resolved crate source. Avoid unrelated upgrades, another UI toolkit, a global theme change and a second runtime.
- Prefer small data types for requests, actions and outcomes. Use exhaustive matches for closed choices. Keep layout calculations and transitions testable without a display. Share a window implementation where behavior really matches.
- Use safe Rust. Create, operate and release widgets on the FLTK thread. The application owns the event loop. Keep slow work in the host. Invoke user callbacks only after releasing internal borrows and retiring the active dialog.
- Give public APIs rustdoc with a runnable or compile-checked example. Specify dismissal, validation failure, owner loss and callback lifetime. Avoid speculative public traits and exposing internals for tests.
- A change to a default button, Escape, label parsing, focus return or cancellation is a behavioral change. Cover it with a regression case. Never infer consent from window closure or presentation failure.

## Checks and reporting

Run these in the library root. The standalone library keeps its generated lockfile local. The host tracks its own lockfile.

```sh
rustc -Vv
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --examples
cargo doc --no-deps
```

Keep the default tests display-independent. Exercise real widgets on a desktop in a separate run. Run doctests separately if your test selection omits them. The [standalone workflow](.github/workflows/check.yml) also checks Rust 1.100.0 on Linux. Report exact commands, target, toolchain, results and any missing display or target. Distinguish a build from a desktop run.

For a staged change, update the affected docs and add a short dated report under `docs/reports/`. Follow the [reporting rules](docs/instructions/EXECUTION.md#report-the-result). For other changes include focused evidence with the change. Use English for project files.
