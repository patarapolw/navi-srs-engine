# Types across the boundary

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
