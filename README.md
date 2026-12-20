# navi-srs-engine

Navigable SRS review engine in Rust, for React Native, Tauri, web and Flutter apps.

It started from the review engine in [lingua_srs](https://github.com/patarapolw/lingua_srs). It
keeps the general idea (SRS style reviews, new-card limits, queue order), but its code, names
and behavior may differ.

| Folder            | What it is                                                                                           |
| ----------------- | ---------------------------------------------------------------------------------------------------- |
| `src/`            | The engine. Every function is written here, once.                                                    |
| `uniffi/`         | Turns on the `uniffi` feature, for Kotlin bindings (Android). Never edited when functions are added. |
| `wasm/`           | Turns on the `wasm` feature, for JavaScript (WebAssembly). Never edited when functions are added.    |
| `bindings-tests/` | Small projects that call each binding: Kotlin, Dart and Node. Each README shows how to use it.       |

Without features the engine is plain Rust, so Flutter (flutter_rust_bridge) and other Rust code use
it directly.

## Using the engine from an app

Each binding has a README that shows what that language gets from the engine today:

- [Kotlin (uniffi)](bindings-tests/kotlin/README.md), for Android and other JVM apps.
- [Dart (flutter_rust_bridge)](bindings-tests/flutter/README.md), for Flutter apps.
- [JavaScript (wasm-bindgen)](bindings-tests/node/README.md), for web pages, Node and other
  JavaScript runtimes.

Each one has:

- a table from the engine's Rust types to the generated ones;
- an example that starts from its imports, then makes a card, reviews it, loads a saved card,
  moves it to FSRS-6 and catches a review error;
- the traps that binding has, such as values that a call uses up.

The examples were run against the bindings when they were written. The binding test in the same
folder makes the same calls, so run it after changing an exported function or type.

## Docs

- [Adding an exported function](docs/adding-a-function.md): write it once in the engine, then
  build each binding.
- [Types across the boundary](docs/types.md): how Rust types map to Kotlin and JavaScript.

## License

MIT, see [LICENSE](LICENSE).

Parts of `src/srs/fsrs.rs` are adapted from
[fsrs-rs](https://github.com/open-spaced-repetition/fsrs-rs), Copyright (c) 2023, Open Spaced
Repetition, under the BSD 3-Clause License. Its notice and disclaimer are in
[LICENSE-fsrs-rs](LICENSE-fsrs-rs).

That license asks binary distributions to reproduce the notice and disclaimer, so apps that ship
the engine should include LICENSE-fsrs-rs with their other license notices.
