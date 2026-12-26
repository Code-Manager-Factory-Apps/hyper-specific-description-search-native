## Native builds

Run these commands from the project root after installing the npm dependencies and Tauri system prerequisites.

```sh
npm run cargo -- check --locked --all-targets
npm run cargo -- test --locked
npm run tauri -- build --debug --no-bundle
```

The npm commands keep a writable `CARGO_HOME`. If it points to a read-only Rust installation, they let Cargo use its per-user cache instead. The Cargo command runs in `src-tauri`.

For a direct check on Linux with a read-only shared cache, run this from the project root.

```sh
CARGO_HOME="$HOME/.cargo" cargo check --locked --manifest-path src-tauri/Cargo.toml
```
