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
