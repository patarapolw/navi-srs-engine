# navi-srs-engine

Navigable SRS review engine in Rust, for React Native, Tauri, web and Flutter apps.

It started from the review engine in [lingua_srs](https://github.com/patarapolw/lingua_srs). It
keeps the general idea (SM-2 style reviews, new-card limits, queue order), but its code, names
and behavior may differ.

| Folder    | What it is                                                                                           |
| --------- | ---------------------------------------------------------------------------------------------------- |
| `src/`    | The engine. Every function is written here, once.                                                    |
| `uniffi/` | Turns on the `uniffi` feature, for Kotlin bindings (Android). Never edited when functions are added. |
| `wasm/`   | Turns on the `wasm` feature, for JavaScript (WebAssembly). Never edited when functions are added.    |

Without features the engine is plain Rust, so Flutter (flutter_rust_bridge) and other Rust code use
it directly.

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
