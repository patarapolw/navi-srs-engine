// Checks the uniffi bindings from Kotlin: that CardState, processReview and
// the enums are exported, and behave as the engine's Rust tests say.

import uniffi.navi_srs.CardState
import uniffi.navi_srs.ReviewException
import uniffi.navi_srs.SrsRating
import uniffi.navi_srs.SrsStatus
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

private const val HOUR_MS = 60L * 60 * 1000
private const val NOW_MS = 1_000L

/** A card never studied. uniffi exports no constructor for records. */
private fun newCard(nowMs: Long) = CardState(
    interval = 0u,
    repetitions = 0u,
    easeFactor = 2.5,
    status = SrsStatus.NEW,
    lapses = 0u,
    dueDate = nowMs,
    lastReviewed = null,
    lastRating = null,
    lastMistakeDate = null,
    introducedAt = null,
)

class CardStateTest {
    @Test
    fun goodOnNewCardIs1Day() {
        val card = newCard(NOW_MS).processReview(SrsRating.GOOD, NOW_MS)

        assertEquals(1u, card.interval)
        assertEquals(SrsStatus.REVIEW, card.status)
        assertEquals(NOW_MS, card.introducedAt)
    }

    @Test
    fun againOnNewCardIs1Hour() {
        val card = newCard(NOW_MS).processReview(SrsRating.AGAIN, NOW_MS)

        assertEquals(NOW_MS + HOUR_MS, card.dueDate)
        assertEquals(SrsStatus.LEARNING, card.status)
    }

    @Test
    fun hardAndEasyOnNewCardThrow() {
        val card = newCard(NOW_MS)

        for (rating in listOf(SrsRating.HARD, SrsRating.EASY)) {
            assertFailsWith<ReviewException.RatingNotOffered> {
                card.processReview(rating, NOW_MS)
            }
        }
    }

    @Test
    fun savedCardReviewsAndStaysUnchanged() {
        val card = newCard(0L).copy(
            status = SrsStatus.REVIEW,
            interval = 6u,
            repetitions = 2u,
            introducedAt = 1L,
        )
        val before = card.copy()

        val reviewed = card.processReview(SrsRating.HARD, NOW_MS)

        // Hard: hidden interval 6 * 1.2 = 7, due in 12 hours, ease -0.15.
        assertEquals(7u, reviewed.interval)
        assertEquals(NOW_MS + 12 * HOUR_MS, reviewed.dueDate)
        assertEquals(2.35, reviewed.easeFactor, 1e-9)
        assertEquals(1L, reviewed.introducedAt)
        // processReview returns a new card and leaves this one unchanged.
        assertEquals(before, card)
    }
}
