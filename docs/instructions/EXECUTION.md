# Paired stage execution

Run one numbered prompt per task. Start Codex from the Audio Editor root with both checkouts available. Select a prompt in `fltk-dialogs/docs/instructions/prompts/`. Work on the local files, leaving commits and publication to the owner unless explicitly requested.

## Ground the change

1. Follow [AGENTS.md](../../AGENTS.md), the [behavior contract](../dialog-contract.md), the [integration guide](../integration.md) and each applicable host instruction. Read both READMEs and the relevant prior reports. Check the host's execution guide, UI contract and native test procedure.
2. Inspect Git roots, branches, diffs, staged changes and submodule status separately. Preserve local work. Discover the active host integration branch locally. Do not guess its name or switch the host to the default branch. Confirm the library has its own branch before editing.
3. Check both manifests, workspaces, toolchain files, Cargo configuration, lockfiles, scripts, CI, feature combinations and native prerequisites. Recheck the resolved crate sources for any API used. The starting configuration is edition 2024, Rust 1.100.1 for development, minimum 1.100 and FLTK 1.5.24 in the host. Keep the GUI feature optional and the audio feature independent.
4. Locate the real caller and tests using `rg`. Trace the trigger through presentation, choice handling, worker completion and teardown. Reproduce the old behavior when possible. Treat scenario names in the prompt as search hints if the local branch has changed. Follow the verified contract and document differences.
5. Keep reusable presentation here and the production adapter in the host. Each stage needs an actual application scenario. Extend a small public example as features land. Do not invent a host feature to exercise an example. If a checkout or desktop is missing, do the independent work, identify the missing check and keep paired acceptance pending.

## Verification

Run the [crate checks](../../AGENTS.md#checks-and-reporting). Add focused display-independent regression tests and exercise the real example. Use the host's standard checks. For the inspected layout, the usual GUI loop from the host root is below.

```sh
cargo fmt --all --check
cargo clippy --locked -p native-spike --features gui --all-targets -- -D warnings
cargo test --locked -p native-spike --features gui
cargo run --locked -p native-spike --features gui --release
```

Use a disposable profile, generated media and separate temporary output paths. Exercise the normal editor with actual actions and visible dialogs. A synthetic spike, injected answer, screenshot of a different window or a green build alone cannot verify the interaction. Check focus, Escape, window close, keyboard activation, duplicate requests and owner teardown. Keep audio callbacks free of GUI access, allocations, locks and blocking work. Never start a real recording to check a dialog without specific authorization.

For initial wiring, changed dependency boundaries and final review, run the host's documented workspace matrix. Recheck feature names first. For each of `--no-default-features`, `--features gui`, `--features audio` and `--features gui,audio` use `cargo clippy --locked --workspace` with the feature selection and `--all-targets -- -D warnings`, then `cargo test --locked --workspace` with that selection. Build both GUI configurations in release mode. Check packaging prerequisites and notices when dependencies change. Keep pre-existing failures visible.

For each interaction stage, require a real desktop run on the active development OS and record the other OS separately. Complete the cross-platform review on Windows x64 and Linux in the final stage. Preserve stricter host requirements. A virtual display is useful for diagnostics and cannot establish Windows DPI or hardware behavior.

## Report the result

- Write `docs/reports/YYYY-MM-DD.<stage>-<slug>.md` in the crate with public-safe design decisions, API and compatibility changes, test names, observed results, limitations and the next dependency. Keep the host's dated report and evidence in the host, following its own instructions. Report both diffs separately.
- For each required check include **PASS**, **FAIL** or **NOT RUN**, exact command or interaction, OS, compiler, profile, features, actual result and reason for missing evidence. Never convert pending work to success. Do not weaken existing tests.
- Update the README and examples to match implemented behavior. Only after all mandatory checks for the stage pass, prepend `IMPLEMENTED` and the ISO date on separate lines to that prompt. Record follow-up platform checks explicitly. Do not mark unrelated prompts.
- If a material decision remains unresolved, explain its consequence and pause only the dependent change. Continue independent checks. The host gitlink is reviewed separately when commits are available.
