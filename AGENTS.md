# AGENTS.md

Instructions for AI coding agents working in this repository. Read this file first, then
[README.md](README.md).

## Project in one paragraph

navi-srs is the SRS review engine from lingua_srs, as a Rust package that Flutter, React Native
and web apps can all depend on. It is a library only: no UI, no storage, no platform APIs. Each
app reaches it through a binding: flutter_rust_bridge (Flutter), uniffi (Kotlin, for Android) or
wasm-bindgen (JavaScript).

## Layout

```
src/       the engine: every exported function is written here, once
uniffi/    navi-srs-uniffi: turns on the "uniffi" feature; Kotlin bindings, uniffi-bindgen binary
wasm/      navi-srs-wasm: turns on the "wasm" feature; JavaScript bindings
bindings-tests/   small projects that call each binding: kotlin/, flutter/, node/
```

The root `Cargo.toml` is both the engine package and the workspace.

## Owner context

- The owner is **learning Rust** through this repository. The owner writes the engine's code.
  Agents explain, point to the docs, suggest the next small step and review. Do not write engine
  code unless the owner asks for a specific piece.
- Explain every Rust change in plain language: what a construct does and why it is used here.
- The owner develops on Windows (PowerShell). Give commands that work there.

## Hard rules

1. **One definition per function.** A function is written once in `src/`. Binding attributes go
   on it behind features (`#[cfg_attr(feature = "uniffi", uniffi::export)]`,
   `#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]`). Never copy a function
   into `uniffi/` or `wasm/`; they stay as they are when functions are added.
2. **Pure engine.** No clock, no randomness from the system, no I/O inside the engine. Time comes in
   as UTC epoch milliseconds; randomness comes from a seed. Functions return new state instead of
   changing it in place. Plain data crosses the boundary: no callbacks.
3. **Without features, plain Rust.** Binding crates are optional dependencies, switched on only by
   the `uniffi` and `wasm` features.
4. **Pinned versions.** `uniffi` and `wasm-bindgen` are pinned exactly. The `wasm-bindgen-cli`
   that apps run must be the same version as `wasm-bindgen` in `Cargo.lock`; update them together.
5. **No new dependencies without asking.** For any proposed crate, say what it does, which bindings
   need it, and its maintenance status. Pin git dependencies to an exact commit.
6. **Stay neutral.** The README and docs describe bindings generically. lingua_srs is the only app
   they name.

## Commands

From the repository root:

```powershell
cargo fmt                     # format (VS Code formats on save with rust-analyzer)
cargo fmt --check             # check formatting without writing
cargo clippy --workspace      # lint
cargo test --workspace        # tests
```

Bindings, as [docs/adding-a-function.md](docs/adding-a-function.md) describes them in full:

```powershell
cargo ndk -t arm64-v8a -t x86_64 build -p navi-srs-uniffi              # Android .so files
cargo run -p navi-srs-uniffi --bin uniffi-bindgen -- generate --library <.so> --language kotlin --out-dir <out>
cargo build -p navi-srs-wasm --target wasm32-unknown-unknown --release  # WebAssembly
```

Binding tests, each from its folder in [bindings-tests/](bindings-tests/README.md):

```powershell
./gradlew test    # bindings-tests/kotlin: uniffi on the JVM
./test.ps1        # bindings-tests/flutter: flutter_rust_bridge in Dart
npm test          # bindings-tests/node: wasm-bindgen in Node
```

Before finishing a change, run `cargo fmt --check`, `cargo clippy --workspace` and
`cargo test --workspace`. If a change touches a binding, run that binding's test too, and say
which you could not run.

## Working agreements

- Ask before big or irreversible changes: adding dependencies, renaming crates or the library
  (apps load it by name), changing exported signatures, deleting files.
- Small steps, one concern per change.
- Say what you checked and what you only inferred. Do not report something as working unless you
  ran it.
- Keep Markdown paragraphs and list items short, one topic each.

## Git

- Commit messages are conventional commits with a detailed body, e.g. `feat: …`, `refactor: …`.
- One logical change per commit, with `Cargo.lock` whenever dependencies change.
- Commit when a change is done; push only when the owner asks. Amend or squash unpushed commits
  freely; never rewrite pushed ones.
- Never commit build output (`target/`, generated bindings).
