// Checks the uniffi bindings from Kotlin: that CardState, its methods, the SM-2
// and FSRS states and the enums are exported, and behave as the engine's Rust
// tests say.

import uniffi.navi_srs.CardSrsState
import uniffi.navi_srs.CardState
import uniffi.navi_srs.FsrsException
import uniffi.navi_srs.MemoryState
import uniffi.navi_srs.ReviewException
import uniffi.navi_srs.Sm2State
import uniffi.navi_srs.SrsRating
import uniffi.navi_srs.SrsStatus
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertIs

private const val HOUR_MS = 60L * 60 * 1000
private const val DAY_MS = 24 * HOUR_MS
private const val NOW_MS = 1_000L

/**
 * A card never studied, on SM-2 as CardState::default() makes it. uniffi
 * exports no constructor for records.
 */
private fun newCard() = CardState(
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

class CardStateTest {
    @Test
    fun goodOnNewSm2CardIs1Day() {
        val card = newCard().processReview(SrsRating.GOOD, NOW_MS)

        assertEquals(NOW_MS + DAY_MS, card.dueDate)
        assertEquals(SrsStatus.REVIEW, card.status)
        assertEquals(NOW_MS, card.introducedAt)
        assertEquals(CardSrsState.Sm2(Sm2State(1u, 1u, 2.5f)), card.srsState)
    }

    @Test
    fun goodOnNewFsrsCardIsAbout2Point3Days() {
        val card = newCard().convertSm2ToFsrs().processReview(SrsRating.GOOD, NOW_MS)

        // FSRS-6's first Good: stability w[2] = 2.3065 days, and at 0.9
        // retention the interval equals the stability.
        val days = (card.dueDate!! - NOW_MS).toDouble() / DAY_MS
        assertEquals(2.3065, days, 1e-4)
        val fsrs = assertIs<CardSrsState.Fsrs>(card.srsState)
        assertEquals(2.3065f, fsrs.v1.stability, 1e-4f)
    }

    @Test
    fun againOnNewCardIs1Hour() {
        val card = newCard().processReview(SrsRating.AGAIN, NOW_MS)

        assertEquals(NOW_MS + HOUR_MS, card.dueDate)
        assertEquals(SrsStatus.LEARNING, card.status)
        assertEquals(true, card.isRelearning)
        assertEquals(0u, card.lapses)
    }

    @Test
    fun hardAndEasyOnNewCardThrow() {
        val card = newCard()

        for (rating in listOf(SrsRating.HARD, SrsRating.EASY)) {
            assertFailsWith<ReviewException.RatingNotOffered> {
                card.processReview(rating, NOW_MS)
            }
        }
    }

    @Test
    fun savedSm2CardReviewsAndStaysUnchanged() {
        val card = newCard().copy(
            srsState = CardSrsState.Sm2(Sm2State(interval = 6u, repetitions = 2u, easeFactor = 2.5f)),
            status = SrsStatus.REVIEW,
            dueDate = 0L,
            introducedAt = 1L,
        )
        val before = card.copy()

        val reviewed = card.processReview(SrsRating.HARD, NOW_MS)

        // Hard: hidden interval 6 * 1.2 = 7, due in 12 hours, ease -0.15.
        val sm2 = assertIs<CardSrsState.Sm2>(reviewed.srsState).v1
        assertEquals(7u, sm2.interval)
        assertEquals(2.35f, sm2.easeFactor, 1e-6f)
        assertEquals(NOW_MS + 12 * HOUR_MS, reviewed.dueDate)
        assertEquals(1L, reviewed.introducedAt)
        // processReview returns a new card and leaves this one unchanged.
        assertEquals(before, card)
    }

    @Test
    fun fsrsCardWithInvalidStateThrowsFsrsError() {
        val card = newCard().copy(
            srsState = CardSrsState.Fsrs(MemoryState(stability = Float.NaN, difficulty = 5f)),
            status = SrsStatus.REVIEW,
            lastReviewed = 0L,
        )

        val error = assertFailsWith<ReviewException.Fsrs> {
            card.processReview(SrsRating.GOOD, NOW_MS)
        }
        assertIs<FsrsException.InvalidInput>(error.v1)
    }
}
