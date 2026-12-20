# Implementation stages

Open **Audio Editor as the working directory** so Codex can edit both repositories. Select one linked file at a time. Read the [shared execution rules](EXECUTION.md) and [checkout guide](../integration.md) first. Use this initial request from that root.

> Execute `fltk-dialogs/docs/instructions/prompts/00010.local-path-and-help.md` only. Work on the local library and its real editor integration. Keep both Git histories separate and report what you actually ran.

| Stage | Library work | Real editor check |
| --- | --- | --- |
| [00010](prompts/00010.local-path-and-help.md) | Child checkout and feature wiring | Long-form Help message |
| [00020](prompts/00020.destructive-confirmation.md) | Two actions and a safe default | Purge History |
| [00030](prompts/00030.save-discard-cancel.md) | Three actions, focus and typed answers | Close a dirty document |
| [00040](prompts/00040.validated-input.md) | Text, validation and masked input | Trim Silence threshold |
| [00050](prompts/00050.diagnostics-and-themes.md) | Warnings, errors, icons, details and copy | Open a damaged WAV |
| [00060](prompts/00060.file-conflicts.md) | Conditional actions and successive questions | WAV conflicts and metadata loss |
| [00070](prompts/00070.session-decisions.md) | Reusable message and choice dialogs | Session save, switch and unresolved items |
| [00080](prompts/00080.lifecycle-notices.md) | Lifecycle, synchronous boundary and cleanup | Worker errors, active recording and final notices |
| [00090](prompts/00090.desktop-acceptance.md) | Standalone and consumer regression checks | Windows and Linux acceptance |

Stages build on the preceding interaction. If a target is unavailable, record it separately. The final review closes any cross-platform gaps. A dated completion marker on an individual prompt records actual acceptance. The presence of these files alone indicates planned work.

The host and library have independent histories. For each stage review the library diff, the host diff and the selected submodule revision separately. Prefer a small working change in both projects to a large speculative API.
