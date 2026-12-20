#!/usr/bin/env bash
# Exercise a two-level desktop package without access to any downstream source.
set -euo pipefail

cd "$(dirname "$0")/.."
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
mkdir -p "$root"/{apps/desktop/src,fltk-dialogs}
cp -R Cargo.toml src README.md "$root/fltk-dialogs/"
cp rust-toolchain.toml "$root/"
cd "$root"

cat > Cargo.toml <<'TOML'
[workspace]
resolver = "3"
members = ["apps/desktop"]
exclude = ["fltk-dialogs"]
TOML
cat > apps/desktop/Cargo.toml <<'TOML'
[package]
name = "dialog-consumer"
version = "0.0.0"
edition = "2024"

[features]
gui = ["dep:fltk", "dep:fltk-dialogs"]
audio = []

[dependencies]
fltk = { version = "=1.5.24", optional = true }
fltk-dialogs = { path = "../../fltk-dialogs", optional = true }
TOML
cat > apps/desktop/src/main.rs <<'RUST'
fn main() {
    #[cfg(feature = "gui")]
    {
        assert_eq!(fltk::app::crate_version(), "1.5.24");
        assert!(fltk::app::api_version() > 0);
        println!("{}", fltk_dialogs::LOCAL_EDIT);
    }
}
RUST

cargo metadata --no-deps --format-version 1 | python3 -c '
import json, sys
m = json.load(sys.stdin)
assert [p["name"] for p in m["packages"]] == ["dialog-consumer"]
assert len(m["workspace_members"]) == 1
'
cargo check --no-default-features
for option in --no-default-features --features=audio; do
    tree=$(cargo tree --locked "$option" --prefix none)
    if grep -q '^fltk' <<< "$tree"; then
        echo "Unexpected FLTK dependency with $option" >&2
        exit 1
    fi
done

# Only this temporary copy receives the probe. No git operation between builds.
printf '\n/// Identifies this disposable build.\npub const LOCAL_EDIT: u8 = 1;\n' >> fltk-dialogs/src/lib.rs
test "$(cargo run --quiet --locked --features gui)" = 1
sed -i 's/LOCAL_EDIT: u8 = 1;/LOCAL_EDIT: u8 = 22;/' fltk-dialogs/src/lib.rs
test "$(cargo run --quiet --locked --features gui)" = 22
cargo tree --locked --features gui,audio --prefix none --no-dedupe --format '{p}' | sort -u > graph
grep -F 'fltk-dialogs v' graph
test "$(grep -c '^fltk v' graph)" = 1
test "$(grep -c '^fltk-sys v' graph)" = 1
grep -Fx 'fltk v1.5.24' graph
grep -Fx 'fltk-sys v1.5.24' graph
echo 'The host used both local edits and one FLTK dependency pair.'
