# Develop inside Audio Editor

Use a **Cargo path dependency** for the edit and build cycle. Use a **Git submodule** to record which revision a fresh checkout should build. Uncommitted library edits are visible on the next Cargo build. A change to the editor branch alone does not back up edits in the library.

## Start with the existing clone

Run the following from the editor root. Compare both roots, branches and remotes locally. Redact credentials from any evidence.

```sh
git status --short --branch
git rev-parse --show-toplevel
git ls-files --stage -- fltk-dialogs .gitmodules
git -C fltk-dialogs rev-parse --show-toplevel
git -C fltk-dialogs status --short --branch
git -C fltk-dialogs remote get-url origin
```

The second Git root must be the nested `fltk-dialogs` directory. Confirm the parent is on the intended integration branch. Leave unrelated edits untouched. If the nested clone predates the first commit and contains no local work, fetch the scaffold and create a local development branch there. The command below uses the open PR. After merge use `origin/master` instead.

```sh
git -C fltk-dialogs fetch origin
git -C fltk-dialogs switch --no-track -c work/dialogs origin/setup/dialogs-and-editor-prompts
```

If a suitable child branch already exists, keep using it. Never reset a dirty child, delete its `.git` or force checkout over files. For an initialized submodule with detached HEAD, create a topic branch at that exact commit before editing.

## Register the clone once

When the current child commit is available on its remote, the child is clean, the host path is untracked and both origins are sibling repositories in the same organization, run the following from the host. Inspect existing submodule entries first. An existing correct registration needs no second add.

```sh
git submodule add ../fltk-dialogs.git fltk-dialogs
git diff --cached -- .gitmodules fltk-dialogs
git ls-files --stage -- fltk-dialogs
git -C fltk-dialogs rev-parse HEAD
```

Git reuses the existing repository. The command stages `.gitmodules` and one entry with mode `160000` whose hash must equal the child HEAD. With unrelated remotes or a fork, use `https://github.com/Maslosoft/fltk-dialogs.git` as the submodule URL after confirming identity. Never put tokens in that URL. If the parent already tracks ordinary files there, preserve them and resolve the conflict before registering. Do not stage a bare nested directory as a shortcut.

## Connect Cargo

Merge the following entries into the existing tables. The example uses the desktop workspace layout verified on 2026-12-20. Recheck it in the active branch.

**Editor root, `Cargo.toml`** — retain the member list and add the exclusion to `[workspace]`.

```toml
[workspace]
exclude = ["fltk-dialogs"]
```

**Desktop package, `spikes/native/Cargo.toml`** — retain the current `fltk` entry, defaults, audio feature and any other existing feature members.

```toml
[features]
gui = ["dep:fltk", "dep:fltk-dialogs"]

[dependencies]
fltk-dialogs = { path = "../../fltk-dialogs", optional = true }
```

No symlink, registry override, second source copy or host path in the library is needed. The child has its own workspace root. In the host, regenerate only the necessary lockfile entries with `cargo check -p native-spike --features gui` and inspect the diff before using `--locked`. Keep the host's exact FLTK version and native feature choices. Stage 00010 moves the example’s compatible FLTK requirement into the library’s normal dependencies once the library itself uses widgets.

```sh
cargo metadata --locked --format-version 1 --no-deps
cargo tree --locked -p native-spike --no-default-features
cargo tree --locked -p native-spike --features audio
cargo tree --locked -p native-spike --features gui -i fltk-dialogs
cargo tree --locked -p native-spike --features gui,audio -i fltk-sys
cargo run --locked -p native-spike --features gui --release
```

Verify the library is absent from the workspace members and the no-GUI build graphs, appears at the local path in GUI builds and shares one resolved `fltk` and `fltk-sys` pair. Use the host's disposable profile procedure before launching. Rebuild after each edit. A launch helper that only starts the last binary cannot prove that the local change was picked up.

## Share a working revision

1. Review and test both diffs separately. When authorized, commit and push library changes in the child first. Pin a commit that a clean clone can fetch. If the child PR was squash-merged, use the resulting commit and rerun the integration checks.
2. Review the parent diff and stage the tested gitlink with `git add -- fltk-dialogs` only when intentionally advancing the pin. Include the host manifest, lockfile, registration, relevant CI, adapter and tests in the host change. Never mix private host files into the library commit.
3. For an existing **clean** host checkout after a pull, run `git submodule update --init --recursive -- fltk-dialogs` before any Cargo command. A new clone can use `git clone --recurse-submodules`. Check the recorded commit with `git submodule status -- fltk-dialogs`. Do not use `--remote` in reproducible builds or run an update over local development work.

**CI pitfall.** Cargo may read the optional path manifest during resolution even with GUI disabled. Initialize the submodule in every host job that uses Cargo, including packaging, notice checks and headless tests. A private child requires its own read access. Verify checkout with the actual runner identity. Never assume a parent token works across private repositories. Keep credentials out of source, logs and untrusted pull requests. If access is missing, continue local integration and record the clean checkout as pending before merging the host change.

## Before a release

The [crates.io index directory](https://github.com/rust-lang/crates.io-index/tree/82b690793f29995ad9848878471e2934a1eb125e/fl/tk) contained neither `fltk-dialogs` nor `fltk_dialogs` on 2026-12-20. The [registry name rules](https://doc.rust-lang.org/cargo/reference/registry-index.html#name-restrictions) treat those spellings as conflicting. Check again before publication. This lookup reserves nothing. If a collision appears, consider `maslosoft-fltk-dialogs` after checking it and update both manifests and documentation together.

From a clean checkout, review the package contents and verify the build without uploading anything.

```sh
cargo generate-lockfile
cargo package --list --locked
cargo publish --dry-run --locked
```

Check that the archive contains the MIT license, README, library sources, examples and tests alongside Cargo's metadata. Keep development instructions, reports and screenshots in the repository. Confirm the publishing account on crates.io before the first release. The company name in the license does not grant registry access.

The crate and the host have separate release decisions. Keep editor material out of public history. After a public crate release the host can choose a versioned registry dependency in a separate change.

## References

Checked 2026-12-20 against [Git submodule add](https://git-scm.com/docs/git-submodule), [Cargo workspace exclusion](https://doc.rust-lang.org/cargo/reference/workspaces.html#the-members-and-exclude-fields), [Cargo path dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#specifying-path-dependencies) and [Rust release notes](https://doc.rust-lang.org/releases.html#version-11001-2026-11-27).
