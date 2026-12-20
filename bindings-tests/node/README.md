# wasm-bindgen binding test

Checks the engine as JavaScript sees it through wasm-bindgen 0.2.130: `npm test` builds
`navi-srs-wasm` for `wasm32-unknown-unknown`, runs `wasm-bindgen --target nodejs` into `pkg/`,
and [test/card_state.test.mjs](test/card_state.test.mjs) calls it in Node.

Run it from this folder with `npm test`. [The binding tests README](../README.md) lists what it
needs.

The example below imports `pkg/` as `--target nodejs` builds it. Apps that run in a browser or a
bundler pass another `--target` to `wasm-bindgen`, which changes how the module is loaded but not
its classes and methods.

## What JavaScript gets

| Rust                     | JavaScript                                                     |
| ------------------------ | -------------------------------------------------------------- |
| `CardState`              | class `CardState`, with `new CardState()`                      |
| `SM2State`               | class `SM2State`, with `new SM2State()`: `interval`, `repetitions`, `ease_factor` |
| `MemoryState`            | class `MemoryState`, with `new MemoryState()`: `stability`, `difficulty` |
| `SrsRating`, `SrsStatus` | objects of numbers: `SrsRating.Good` is `2`, `SrsStatus.New` is `0` |
| `ReviewError`            | an `Error` with the Rust `Display` text as its `message`       |
| `i64` times              | `bigint`, and `undefined` where Rust has `None`                |
| `u32`, `f32`             | `number`                                                       |

Names stay snake_case: `due_date`, `process_review`.

## Classes point into wasm memory

Each instance points to a Rust value in wasm memory; it is not a plain object:

- Constructors take no arguments and return the default value. Fill in a value through its field
  setters.
- `CardState` hides its `srs_state` field, as wasm-bindgen cannot export an enum that carries
  data. Read and replace it with `sm2_state()`, `fsrs_state()`, `with_sm2_state()` and
  `with_fsrs_state()`.
- `process_review` and `convert_sm2_to_fsrs` return a new card and leave the one they are called
  on unchanged.
- A state passed to `with_sm2_state()` or `with_fsrs_state()` is used up: wasm-bindgen moves it
  into Rust and empties the JavaScript object, so using it afterwards throws.
- `free()` releases an instance at once; otherwise it is released when garbage collected.

## Example

```js
// From an ES module. From CommonJS:
// const { CardState, SM2State, SrsRating, SrsStatus } = require("./pkg/navi_srs_wasm.js");
import { CardState, SM2State, SrsRating, SrsStatus } from "./pkg/navi_srs_wasm.js";

const nowMs = BigInt(Date.now());

// A card never studied, on SM-2.
const card = new CardState();

const reviewed = card.process_review(SrsRating.Good, nowMs);
reviewed.sm2_state().interval; // 1

// Load a saved card: its SM-2 state, then its plain fields.
const state = new SM2State();
state.interval = 6;
state.repetitions = 2;
state.ease_factor = 2.5;
const saved = new CardState().with_sm2_state(state); // `state` is used up here
saved.status = SrsStatus.Review;
saved.introduced_at = 1n;

// Move it to FSRS-6.
const fsrs = saved.convert_sm2_to_fsrs();
fsrs.fsrs_state().stability;

try {
  card.process_review(SrsRating.Hard, nowMs);
} catch (e) {
  // e.message: "the card does not offer this rating"
}
```
