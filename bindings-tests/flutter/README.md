# flutter_rust_bridge binding test

Checks the engine as Dart sees it through flutter_rust_bridge 2.13: the codegen scans `navi-srs`
as a third-party crate, as a Flutter app would, and
[test/card_state_test.dart](test/card_state_test.dart) calls the generated Dart.

Run it from this folder with `./test.ps1`. It generates the bindings, builds the library in
`rust/` and runs `dart test`. [The binding tests README](../README.md) lists what it needs.

## What Dart gets

The generated Dart lands in `lib/src/rust/`. An app imports `frb_generated.dart` for `RustLib`
and `third_party/navi_srs.dart` for the engine's types, and calls `await RustLib.init()` once
before any other call, as the example below does.

| Rust                     | Dart                                                        |
| ------------------------ | ----------------------------------------------------------- |
| `CardState`              | opaque class: plain fields as getters and setters, methods  |
| `SM2State`               | `SM2State`, an immutable class with `interval`, `repetitions`, `easeFactor` |
| `MemoryState`            | `MemoryState`, an immutable class with `stability`, `difficulty` |
| `SrsRating`, `SrsStatus` | Dart enums; `SrsStatus.new_`, as `new` is a keyword         |
| `ReviewError`            | Dart enum, thrown as is: `ratingNotOffered`, `fsrsInvalidInput` |
| `i64` times              | `PlatformInt64`: `int` on native, `BigInt` on the web       |

## CardState is opaque

flutter_rust_bridge makes `CardState` an opaque Rust object, because its `srs_state` field holds
an enum that carries data ([docs/types.md](../../docs/types.md#enums-that-carry-data) says why).
So:

- Plain fields (`status`, `dueDate`, `lapses` and so on) are getters and setters that run at once.
- Methods return a `Future`: `processReview`, `convertSm2ToFsrs`, and the SM-2 or FSRS state
  accessors `sm2State`, `fsrsState`, `withSm2State` and `withFsrsState`.
- `srsState` is exported but opaque; read the state through the accessors instead.
- Each method returns a new `CardState` and leaves the one it is called on unchanged.
- The Rust value is freed when the Dart object is garbage collected, or at once with `dispose()`.

## Example

```dart
// <app> is the package name in the app's pubspec.yaml.
import 'package:<app>/src/rust/frb_generated.dart';
import 'package:<app>/src/rust/third_party/navi_srs.dart';

Future<void> example(int nowMs) async {
  // Loads the library; call it once, before any other call.
  await RustLib.init();

  // A card never studied, on SM-2.
  final card = await CardState.newInstance();

  final reviewed = await card.processReview(rating: SrsRating.good, nowMs: nowMs);
  final sm2 = await reviewed.sm2State(); // SM2State(interval: 1, repetitions: 1, ...)

  // Load a saved card: its SM-2 state, then its plain fields.
  final saved = await (await CardState.newInstance()).withSm2State(
    state: const SM2State(interval: 6, repetitions: 2, easeFactor: 2.5),
  );
  saved.status = SrsStatus.review;
  saved.introducedAt = 1;

  // Move it to FSRS-6.
  final fsrs = await saved.convertSm2ToFsrs();
  final memory = await fsrs.fsrsState(); // MemoryState(stability: ..., difficulty: ...)

  try {
    await card.processReview(rating: SrsRating.hard, nowMs: nowMs);
  } on ReviewError catch (e) {
    // ReviewError.ratingNotOffered: a New card offers only Again and Good.
  }
}
```
