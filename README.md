# navi-srs-engine

Navigable SRS review engine in Rust, exported from [lingua_srs](https://github.com/patarapolw/lingua_srs) to be reused in React Native, Tauri, and web projects, as well as Flutter, lingua_srs itself.

| Folder    | What it is                                                                                           |
| --------- | ---------------------------------------------------------------------------------------------------- |
| `src/`    | The engine. Every function is written here, once.                                                    |
| `uniffi/` | Turns on the `uniffi` feature, for Kotlin bindings (Android). Never edited when functions are added. |
| `wasm/`   | Turns on the `wasm` feature, for JavaScript (WebAssembly). Never edited when functions are added.    |

Without features the engine is plain Rust, so Flutter (flutter_rust_bridge) and other Rust code use
it directly.

## Docs

- [Adding an exported function](docs/adding-a-function.md): write it once in the engine, then build each binding.
- [Types across the boundary](docs/types.md): how Rust types map to Kotlin and JavaScript.
