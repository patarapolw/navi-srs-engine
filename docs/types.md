# Types across the boundary

| Rust           | Kotlin (uniffi)             | JavaScript (WASM)           |
| -------------- | --------------------------- | --------------------------- |
| `u32`          | `UInt`                      | `number`                    |
| `i32`, `bool`  | `Int`, `Boolean`            | `number`, `boolean`         |
| `f32`, `f64`   | `Float`, `Double`           | `number`                    |
| `i64`, `u64`   | `Long`, `ULong`             | `bigint`                    |
| `String`       | `String`                    | `string`                    |
| `Option<T>`    | `T?`                        | `T \| undefined`            |
| C-style enum   | `enum class`                | `enum` of numbers           |
| struct         | `data class`                | class backed by wasm memory |
| `Result<T, E>` | `T`, throws `E`'s exception | `T`, throws an `Error`      |

Prefer `u32`, `i32` and `f64` where the values fit. `i64` and `u64` arrive in JavaScript as
`bigint`. Kotlin's unsigned types may need converting where an API takes only signed ones (React
Native's native modules, for example).

## Structs, enums and methods

`CardState` sets the pattern. Each binding attribute sits behind its feature:

```rust
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct CardState { /* pub fields */ }
```

- Enums take `derive(uniffi::Enum)` and the same `wasm_bindgen` line.
- Always write the full path `wasm_bindgen::prelude::wasm_bindgen`. It needs no `use`, which
  would otherwise need its own `#[cfg(feature = "wasm")]`.
- Options inside a `wasm_bindgen` block, such as `wasm_bindgen(constructor)`, stay short: the
  outer attribute reads them, so they are not paths.

Methods go in `impl` blocks, split by what each binding supports:

- Exported methods: one block with `#[cfg_attr(feature = "uniffi", uniffi::export)]` and the
  `wasm_bindgen` line. uniffi 0.31 supports methods on records, and copies the whole record across
  on each call.
- A constructor: its own block with only the `wasm_bindgen` line, and
  `#[cfg_attr(feature = "wasm", wasm_bindgen(constructor))]` on the function. uniffi does not
  support constructors on records; Kotlin builds the data class directly.
- Private helpers: a plain block with no binding attributes.

flutter_rust_bridge needs no attributes. It turns a struct with `pub` fields into a Dart class,
and `&self` methods into Dart methods.

## In JavaScript

A struct is a class instance that points into wasm memory, not a plain object:

- Its fields are getters and setters, so an app loads a saved card by setting them.
- Each method that returns a struct returns a new instance.
- `free()` releases an instance; using it afterwards throws.
- Field and method names stay snake_case (`due_date`, `process_review`).

## Errors

An error is an enum that implements `Display` and `std::error::Error`, as `ReviewError` does:

- uniffi: `#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]`. Kotlin gets a sealed
  exception class, named with `Exception` in place of `Error`, and the method is
  `@Throws`. Its `message` is empty unless the enum uses `#[uniffi(flat_error)]`.
- WASM: `impl From<ReviewError> for JsValue` behind the `wasm` feature, converting through
  `JsError`. JavaScript gets an `Error` with the `Display` text. The TypeScript signature shows
  only the `Ok` type.
- flutter_rust_bridge: the `Err` becomes a Dart exception.
