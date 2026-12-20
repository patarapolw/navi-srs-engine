# Binding tests

Small projects that check each binding builds, exports the engine and runs it. They are not
apps. Each one builds the engine from this repository, generates its bindings and calls them
from the binding's own language.

| Folder     | Binding             | Runs on                              | Command          |
| ---------- | ------------------- | ------------------------------------ | ---------------- |
| `kotlin/`  | uniffi              | the JVM, with this machine's library | `./gradlew test` |
| `flutter/` | flutter_rust_bridge | Dart, without Flutter                | `./test.ps1`     |
| `node/`    | wasm-bindgen        | Node                                 | `npm test`       |

Run each command from its folder. Generated bindings and build output stay in each folder and
are ignored by git.

Each folder's README shows what that language gets from the engine today: the generated types,
how to make and load a card, and how errors arrive. See [kotlin/](kotlin/README.md),
[flutter/](flutter/README.md) and [node/](node/README.md).

## What each needs

- `kotlin/`: Java 17 or newer. The Gradle wrapper downloads Gradle and Kotlin.
- `flutter/`: the Dart SDK and `flutter_rust_bridge_codegen` at the version in
  `flutter/pubspec.yaml`. All flutter_rust_bridge packages must be the same version.
- `node/`: Node, the `wasm32-unknown-unknown` target and `wasm-bindgen-cli` at the version of
  `wasm-bindgen` in `Cargo.lock`.

## Limits

- `kotlin/` runs the generated Kotlin on the JVM, not on Android. The Android `.so` files built
  with cargo ndk are not loaded.
- `flutter/` is a pure Dart package. It checks the generated Dart and Rust, not a Flutter app's
  build.
- The Rust crate in `flutter/rust/` has its own Cargo workspace, so the engine's
  `cargo test --workspace` does not build it.

When a change adds or changes an exported function or type, add a test for it in each project
and update that project's README.
