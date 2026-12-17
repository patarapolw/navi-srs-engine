# navi-srs

The SRS review engine in Rust, exported from [lingua_srs](https://github.com/patarapolw/lingua_srs) to be reused in React Native and web projects, as well as Flutter, lingua_srs itself.

| Folder    | What it is                                                                                           |
| --------- | ---------------------------------------------------------------------------------------------------- |
| `src/`    | The engine. Every function is written here, once.                                                    |
| `uniffi/` | Turns on the `uniffi` feature, for Kotlin bindings (Android). Never edited when functions are added. |
| `wasm/`   | Turns on the `wasm` feature, for JavaScript (WebAssembly). Never edited when functions are added.    |

Without features the engine is plain Rust, so Flutter (flutter_rust_bridge) and other Rust code use
it directly.

## Adding an exported function

A function is written once in the engine. Each binding then picks it up when it is rebuilt. As an
example, this adds `pub fn subtract(left: u32, right: u32) -> u32`.

### 1. Write it in the engine

In [src/lib.rs](src/lib.rs), or a module of it, put both binding attributes on the function:

```rust
#[cfg_attr(feature = "uniffi", uniffi::export)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub fn subtract(left: u32, right: u32) -> u32 {
    left - right
}
```

Each attribute applies only when its feature is on. `uniffi::setup_scaffolding!()` stays once, at
the top of `src/lib.rs`.

Add a test next to it, then check from the repository root:

```powershell
cargo fmt
cargo clippy --workspace
cargo test --workspace
```

### 2. Kotlin (Android): uniffi

Build the library for each Android ABI, then generate the Kotlin from it. This needs
`cargo install cargo-ndk`, the Rust Android targets and the Android NDK:

```powershell
cargo ndk -t arm64-v8a -t x86_64 build -p navi-srs-uniffi
cargo run -p navi-srs-uniffi --bin uniffi-bindgen -- generate `
  --library target/aarch64-linux-android/debug/libnavi_srs_uniffi.so `
  --language kotlin --out-dir <out>
```

The Kotlin has `fun subtract(left: UInt, right: UInt): UInt` in package `uniffi.navi_srs`, and
loads `libnavi_srs_uniffi.so` through JNA (5.12.0 or newer). An app copies the `.so` files into its
`jniLibs/` and exposes the functions it needs. In React Native, that is a native module: one line
per function.

### 3. JavaScript: wasm-bindgen

Build the WebAssembly, then generate the JavaScript glue and TypeScript types. This needs
`rustup target add wasm32-unknown-unknown` and `wasm-bindgen-cli` at exactly the version in
`Cargo.lock`:

```powershell
cargo build -p navi-srs-wasm --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir <out> target/wasm32-unknown-unknown/release/navi_srs_wasm.wasm
```

`subtract` appears in the glue by itself. With a bundler that cannot resolve
`new URL(..., import.meta.url)` (Metro, for one), add `--omit-default-module-path` and pass the
`.wasm` file's URL to `init()`.

### 4. Flutter (lingua_srs): flutter_rust_bridge

flutter_rust_bridge reads `src/` itself (`rust_input: crate::api,navi-srs` in the app's
`flutter_rust_bridge.yaml`), so the function needs no attribute and no wrapper. In the Flutter
app, regenerate the Dart:

```powershell
flutter_rust_bridge_codegen generate
```

## Types across the boundary

| Rust                 | Kotlin (uniffi)            | JavaScript (WASM)   |
| -------------------- | -------------------------- | ------------------- |
| `u32`                | `UInt`                     | `number`            |
| `i32`, `f64`, `bool` | `Int`, `Double`, `Boolean` | `number`, `boolean` |
| `i64`, `u64`         | `Long`, `ULong`            | `bigint`            |
| `String`             | `String`                   | `string`            |

Prefer `u32`, `i32` and `f64` where the values fit. `i64` and `u64` arrive in JavaScript as
`bigint`. Kotlin's unsigned types may need converting where an API takes only signed ones (React
Native's native modules, for example).

Structs and enums need their own attributes, for example
`#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]` on a struct and
`#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]` on an enum. For WASM, send them as plain
objects through serde. Settle the pattern with the first struct, `CardState`, and add it here.
