# AGENTS.md

Instructions for AI coding agents working in this repository. Read this file first, then
[README.md](README.md).

## Project in one paragraph

navi-srs is an SRS review engine in Rust that Flutter, React Native, Tauri and web apps can all
depend on. It is a library only: no UI, no storage, no platform APIs. Each
app reaches it through a binding: flutter_rust_bridge (Flutter), uniffi (Kotlin, for Android) or
wasm-bindgen (JavaScript).

## Scope

- The engine started from lingua_srs's Dart engine. lingua_srs is a reference, not a source to
  match, and may or may not use the engine later.
- It keeps the general idea: SRS style reviews, new-card limits, queue order. Code, names and
  behavior may differ.
- Field names, JSON included, need not match lingua_srs's.
- No golden tests against lingua_srs fixtures. The owner vets each test's expected behavior;
  lingua_srs's tests are a starting point for cases, not the spec.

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
- Agents may draft doc comments and code comments for the owner to type in; credit them as the
  Git section says.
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
6. **Stay neutral; this repository is public.** Describe consumers generically (React Native,
   Tauri, web, Flutter) everywhere: files, code comments, commit messages, issues and PRs.
   lingua_srs is the only app that may be named.
7. **Apps build from this working copy.** Apps build the Kotlin and WASM bindings straight from
   this folder, unpinned, uncommitted changes included. Keep both binding builds working on main.

## Commands

From the repository root:

```powershell
cargo fmt                     # format (VS Code formats on save with rust-analyzer)
cargo fmt --check             # check formatting without writing
cargo clippy --workspace      # lint
cargo test --workspace        # tests
cargo +nightly fmt --check -- --config error_on_line_overflow=true,error_on_unformatted=true  # code and comments within 100 columns
```

The last check needs the nightly toolchain: rustfmt offers those two options only on nightly.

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

Before finishing a change, run `cargo fmt --check`, the nightly line-width check above,
`cargo clippy --workspace`, `cargo test --workspace`, `cargo build -p navi-srs-uniffi` and
`cargo build -p navi-srs-wasm --target wasm32-unknown-unknown`. If a change touches a binding,
run that binding's test too, and say which you could not run.

On a branch, the binding tests may fall behind changes to exported functions and types. While
they do, open the pull request as a draft. Update them and run all three before marking it ready
for review, not after each commit.

CI ([.github/workflows/ci.yml](.github/workflows/ci.yml)) runs the engine checks above on every
push, with warnings as errors. It runs the three binding tests on main and on pull requests that
are not drafts, so marking a pull request ready for review runs them.

Each `bindings-tests/*/README.md` shows what that language gets from the engine. Update it along
with the binding test when an exported function or type changes. If one outgrows a README,
propose moving it to `docs/bindings/`.

## Working agreements

- Ask before big or irreversible changes: adding dependencies, changing exported signatures,
  deleting files.
- Never rename the crates or packages (navi-srs, navi-srs-uniffi, navi-srs-wasm): apps load
  them by name.
- Small steps, one concern per change.
- Say what you checked and what you only inferred. Do not report something as working unless you
  ran it.
- Keep Markdown paragraphs and list items short, one topic each.
- Markdown files: wrap prose at 100 columns. Tables, code blocks and unbreakable lines (a long
  URL) stay as they are. GitHub renders a single newline in a `.md` file as a space.
- No forced line breaks in Markdown files: start a new paragraph or a list. Never two trailing
  spaces; `\` only if a break is truly needed.
- Issue and PR bodies and comments: one line per paragraph, as GitHub shows every newline there
  as a line break.

## Git

- Commit messages are conventional commits with a detailed body, e.g. `feat: …`, `refactor: …`.
- When an exported function or type is renamed, removed or changes shape, say so in the commit
  body: `breaking for bindings: …`.
- One logical change per commit, with `Cargo.lock` whenever dependencies change.
- Commit when a change is done; push only when the owner asks. Amend or squash unpushed commits
  freely; never rewrite pushed ones.
- Never commit build output (`target/`, generated bindings).
- Add `Co-Authored-By: Claude …` only when Claude wrote part of the change: new text (claims,
  rules, examples) or code. Proofreading and mechanical changes (renames, formatting,
  rewrapping) alone do not count, nor does writing only the commit message.
- When the owner types in wording Claude suggested, credit it where the body describes that part,
  e.g. "The doc comments, worded by Claude, …". No separate attribution section.
- A deletion the owner makes is the owner's alone, even when Claude suggested it: deleting code
  or text adds no `Co-Authored-By: Claude` line and no credit in the body.
