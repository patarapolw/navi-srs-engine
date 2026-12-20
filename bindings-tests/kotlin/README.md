# uniffi binding test

Checks the engine as Kotlin sees it through uniffi 0.31: Gradle builds `navi-srs-uniffi` for this
machine, generates the Kotlin into `build/generated/uniffi/`, and
[CardStateTest.kt](src/test/kotlin/CardStateTest.kt) calls it on the JVM.

Run it from this folder with `./gradlew test`. [The binding tests README](../README.md) lists what
it needs.

## What Kotlin gets

Everything is in the package `uniffi.navi_srs`.

| Rust                     | Kotlin                                                          |
| ------------------------ | --------------------------------------------------------------- |
| `CardState`              | `data class CardState`, with methods                            |
| `CardSRSState`           | `sealed class CardSrsState`: `Sm2(v1: Sm2State)`, `Fsrs(v1: MemoryState)` |
| `SM2State`               | `data class Sm2State(interval: UInt, repetitions: UInt, easeFactor: Float)` |
| `MemoryState`            | `data class MemoryState(stability: Float, difficulty: Float)`   |
| `SrsRating`, `SrsStatus` | `enum class`, with upper-case names: `SrsRating.GOOD`, `SrsStatus.NEW` |
| `ReviewError`            | `sealed class ReviewException`: `RatingNotOffered`, `FsrsInvalidInput` |
| `i64` times              | `Long`, and `Long?` where Rust has `Option<i64>`                |

`FsrsException` is exported too, but no exported function throws it.

## CardState is a data class

uniffi copies the whole record across on each call, so a `CardState` is plain Kotlin data:

- An app builds one directly, with `srsState = CardSrsState.Sm2(...)` or `CardSrsState.Fsrs(...)`.
  uniffi exports no constructor for records.
- Methods: `processReview`, `convertSm2ToFsrs`, and the state accessors `sm2State`, `fsrsState`,
  `withSm2State` and `withFsrsState`. Each returns a new `CardState`.
- `processReview` and `convertSm2ToFsrs` are `@Throws(ReviewException::class)`.
- They run synchronously; call them off the main thread if that matters to the app.

## Example

```kotlin
import uniffi.navi_srs.CardSrsState
import uniffi.navi_srs.CardState
import uniffi.navi_srs.ReviewException
import uniffi.navi_srs.Sm2State
import uniffi.navi_srs.SrsRating
import uniffi.navi_srs.SrsStatus

fun example(nowMs: Long) {
    // A card never studied, on SM-2, as CardState::default() makes it.
    val card = CardState(
        srsState = CardSrsState.Sm2(Sm2State(interval = 0u, repetitions = 0u, easeFactor = 2.5f)),
        isRelearning = false,
        status = SrsStatus.NEW,
        lapses = 0u,
        dueDate = null,
        lastReviewed = null,
        lastRating = null,
        lastMistakeDate = null,
        introducedAt = null,
    )

    val reviewed = card.processReview(SrsRating.GOOD, nowMs)
    val sm2 = reviewed.sm2State() // Sm2State(interval=1, repetitions=1, easeFactor=2.5)

    // Move it to FSRS-6.
    val fsrs = reviewed.convertSm2ToFsrs()
    when (val state = fsrs.srsState) {
        is CardSrsState.Fsrs -> state.v1.stability
        is CardSrsState.Sm2 -> state.v1.interval
    }

    try {
        card.processReview(SrsRating.HARD, nowMs)
    } catch (e: ReviewException.RatingNotOffered) {
        // A New card offers only Again and Good.
    }
}
```
