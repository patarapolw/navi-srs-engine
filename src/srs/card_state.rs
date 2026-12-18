use crate::{MIN_EASE_FACTOR, ReviewError};

use super::{DEFAULT_EASE_FACTOR, SrsRating, SrsStatus};

const HOUR_MS: i64 = 60 * 60 * 1000;
const DAY_MS: i64 = 24 * HOUR_MS;

/// How soon a card rated Again comes back.
// lingua_srs: 1 hour.
const AGAIN_DELAY_MS: i64 = HOUR_MS;
/// How soon a card rated Hard comes back.
// lingua_srs (#44): 12 hours, whatever the interval.
const HARD_DELAY_MS: i64 = 12 * HOUR_MS;

/// The scheduling state of one card: everything the engine needs to schedule
/// its next review. App data such as the card's id or notes stays in the app.
///
/// Times are UTC epoch milliseconds.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Debug, Clone, PartialEq)]
pub struct CardState {
    /// The interval in days that the next review grows from.
    ///
    /// SM-2: `I(n−1)`, the last interval.
    pub interval: u32,
    /// Reviews answered right since the card was last rated Again.
    ///
    /// SM-2: `n`. It decides whether the next interval is the fixed 1 day,
    /// the fixed 6 days, or `interval × EF`.
    pub repetitions: u32,
    /// How fast the interval grows; never below [`MIN_EASE_FACTOR`].
    ///
    /// SM-2: `EF`, the multiplier.
    pub ease_factor: f64,
    /// Where the card is in its life.
    ///
    /// Scheduling:
    /// - An Again on a New card, or on a card still in its relearning step
    ///   (Learning with interval 0), costs no ease and no lapse.
    /// - A New card accepts only Again and Good.
    /// - `lingua_srs` counts Learning cards as recent mistakes.
    ///
    /// Stats: the first review of a New card sets [`Self::introduced_at`].
    pub status: SrsStatus,
    /// How many times the card was forgotten after it had been learned.
    ///
    /// Stats:
    /// - It grows only when the card is neither New nor relearning, and the
    ///   scheduler never reads it.
    /// - `lingua_srs` flags cards with many lapses as leeches and records
    ///   lapses in the review log.
    pub lapses: u32,
    /// When the card is next due.
    pub due_date: i64,
    /// When the card was last reviewed, or `None` if never.
    ///
    /// Scheduling: `lingua_srs` counts a Learning card reviewed in the last 48
    /// hours as a recent mistake, and exempts a card due less than 24 hours
    /// after its review from the rolling 24-hour review limit. It also
    /// measures the time until the next review that a rating would give
    /// from it.
    pub last_reviewed: Option<i64>,
    /// The rating of the last review, or `None` if never reviewed.
    ///
    /// Scheduling: `lingua_srs` decides with it and
    /// [`Self::last_mistake_date`] whether the card counts as a recent
    /// mistake.
    pub last_rating: Option<SrsRating>,
    /// When the card was last rated Again, or `None` if never.
    ///
    /// Scheduling: `lingua_srs` counts a card rated Again in the last 48 hours
    /// as a recent mistake, for the recent-mistakes practice.
    pub last_mistake_date: Option<i64>,
    /// When the card was first reviewed, or `None` while it is new.
    ///
    /// Scheduling: `lingua_srs` counts the cards introduced in the last 24
    /// hours against its new-card limit.
    ///
    /// Stats:
    /// - Set only on the review of a New card.
    /// - `lingua_srs` also uses it in study statistics and lessons.
    pub introduced_at: Option<i64>,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl CardState {
    /// A card never studied, due at `now_ms`.
    #[cfg_attr(feature = "wasm", wasm_bindgen(constructor))]
    pub fn new(now_ms: i64) -> Self {
        Self {
            interval: 0,
            repetitions: 0,
            ease_factor: DEFAULT_EASE_FACTOR,
            status: SrsStatus::New,
            lapses: 0,
            due_date: now_ms,
            last_reviewed: None,
            last_rating: None,
            last_mistake_date: None,
            introduced_at: None,
        }
    }
}

impl CardState {
    /// Whether the card was rated Again and has not been answered right since:
    /// it is in the 1 h relearning step, waiting for Hard, Good or Easy.
    fn is_relearning(&self) -> bool {
        self.status == SrsStatus::Learning && self.interval == 0
    }

    /// The hidden interval in days that a Hard review gives the card. It is not
    /// shown (Hard always comes back in [`HARD_DELAY_MS`]) but it is what the
    /// next review grows from. It is shorter than [`Self::good_interval`]
    /// whenever possible: it can only equal it when Good is 1 day.
    fn hard_interval(&self) -> u32 {
        // lingua_srs (#44): Hard is shorter than Good whenever possible, and
        // 1 day only when Good is 1 day.
        let good = self.good_interval();
        if good <= 1 {
            return 1;
        }
        // Anki: Hard multiplies the interval by 1.2, ignoring ease
        // (`hard_multiplier: 1.2`).
        // lingua_srs: at least 1 day, as a card fresh from Again has
        // interval 0.
        let raw = 1.max((self.interval as f64 * 1.2).round() as u32);
        raw.min(good - 1)
    }

    /// Days until the next review if the card is rated Good now. Past the first
    /// two repetitions it grows by at least a day, otherwise a 1 day card with
    /// an ease below 1.5 rounds back to 1 day on every Good.
    fn good_interval(&self) -> u32 {
        match self.repetitions + 1 {
            // SM-2 (1990): I(1) = 1, I(2) = 6. The SM-2 text gives no reason
            // for 6.
            // Speculation: Wozniak tuned 6 from his own learning data before
            // SM-2; it is about 1 × 2.5 × 2.5, with 2.5 the starting ease.
            1 => 1,
            2 => 6,
            _ => {
                // SM-2 (1990): I(n) = I(n-1) × EF.
                // lingua_srs: rounds to nearest. SM-2 rounds up ("If interval
                // is a fraction, round it up").
                let grown = (self.interval as f64 * self.ease_factor).round() as u32;
                // Anki: at least a day longer than the previous interval.
                // Without it, a 1 day card with an ease below 1.5 would stay
                // at 1 day.
                grown.max(self.interval + 1)
            }
        }
    }

    /// Days until the next review if the card is rated Easy now. Always longer
    /// than [`Self::good_interval`], and at least 2 days. With the ease at or
    /// above [`MIN_EASE_FACTOR`], Easy grows about 1.3x Good, so the labels
    /// `lingua_srs` shows for the two never match.
    fn easy_interval(&self) -> u32 {
        let raw = match self.repetitions + 1 {
            // Anki: 4 days for the first Easy (`graduating_interval_easy: 4`).
            1 => 4,
            // lingua_srs: 10 days for the second Easy, no source.
            // Speculation: the first Easy interval times the starting ease,
            // 4 × 2.5 = 10, following SM-2's 1 → 6.
            2 => 10,
            // Anki: an easy bonus of 1.3 on top of ease
            // (`easy_multiplier: 1.3`).
            _ => (self.interval as f64 * self.ease_factor * 1.3).round() as u32,
        };

        // lingua_srs (#44): Easy is always longer than Good, and at least
        // 2 days.
        2.max(self.good_interval() + 1).max(raw)
    }
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl CardState {
    /// Applies the SM-2 algorithm to the card for `rating` given at `now_ms`,
    /// and returns the reviewed card. The card it is called on is unchanged.
    ///
    /// Again and Hard are rescheduled within 24 h: Again in 1 hour, Hard in
    /// 12 hours. The interval in days they leave on the card is not shown,
    /// but it is what the next review grows from.
    ///
    /// Again on a card that is still relearning (rated Again and not answered
    /// right since) brings it back in 1 hour as usual, but counts no new lapse
    /// and takes no more ease: those belong to forgetting a learned card, not
    /// to failing the relearning step. The same goes for a card never studied
    /// before ([`SrsStatus::New`]): failing it on first sight is not
    /// forgetting it, so it becomes [`SrsStatus::Learning`], due in 1 hour,
    /// with no lapse and its ease unchanged.
    ///
    /// # Errors
    ///
    /// [`ReviewError::RatingNotOffered`] for Hard or Easy on a
    /// [`SrsStatus::New`] card, which offers only Again and Good.
    pub fn process_review(&self, rating: SrsRating, now_ms: i64) -> Result<CardState, ReviewError> {
        // lingua_srs: a card seen for the first time has nothing to judge Hard
        // or Easy against, so its UI offers only Again and Good.
        if self.status == SrsStatus::New && matches!(rating, SrsRating::Hard | SrsRating::Easy) {
            return Err(ReviewError::RatingNotOffered);
        }

        // Anki: failing a card again while relearning costs no more ease.
        // lingua_srs (#344): nor another lapse.
        // lingua_srs (#424): failing a New card is no lapse either.
        let no_lapse = self.is_relearning() || self.status == SrsStatus::New;

        let last_reviewed = Some(now_ms);
        let last_rating = Some(rating);
        let introduced_at = if self.status == SrsStatus::New {
            Some(now_ms)
        } else {
            self.introduced_at
        };

        Ok(match rating {
            // SM-2 (1990): a failed card starts the repetitions over.
            // Anki: ease −0.2. SM-2 leaves EF unchanged on a failure.
            SrsRating::Again => CardState {
                interval: 0,
                repetitions: 0,
                ease_factor: if no_lapse {
                    self.ease_factor
                } else {
                    MIN_EASE_FACTOR.max(self.ease_factor - 0.2)
                },
                status: SrsStatus::Learning,
                lapses: if no_lapse {
                    self.lapses
                } else {
                    self.lapses + 1
                },
                due_date: now_ms + AGAIN_DELAY_MS,
                last_reviewed,
                last_rating,
                last_mistake_date: Some(now_ms),
                introduced_at,
            },
            // Anki: ease −0.15. SM-2 gives −0.14 for grade 3 (correct with
            // serious difficulty).
            SrsRating::Hard => CardState {
                interval: self.hard_interval(),
                repetitions: self.repetitions + 1,
                ease_factor: MIN_EASE_FACTOR.max(self.ease_factor - 0.15),
                status: SrsStatus::Review,
                lapses: self.lapses,
                due_date: now_ms + HARD_DELAY_MS,
                last_reviewed,
                last_rating,
                last_mistake_date: self.last_mistake_date,
                introduced_at,
            },
            // SM-2 (1990): Good leaves the ease unchanged, as SM-2's grade 4.
            SrsRating::Good => {
                // Calculate `interval` once, and use it to calculate
                // `due_date` later.
                let interval = self.good_interval();
                CardState {
                    interval,
                    repetitions: self.repetitions + 1,
                    ease_factor: self.ease_factor,
                    status: SrsStatus::Review,
                    lapses: self.lapses,
                    due_date: now_ms + interval as i64 * DAY_MS,
                    last_reviewed,
                    last_rating,
                    last_mistake_date: self.last_mistake_date,
                    introduced_at,
                }
            }
            // Anki: ease +0.15, with no upper limit. SM-2 gives +0.1 for
            // grade 5, also with no upper limit.
            SrsRating::Easy => {
                // Calculate `interval` once, and use it to calculate
                // `due_date` later.
                let interval = self.easy_interval();
                CardState {
                    interval,
                    repetitions: self.repetitions + 1,
                    ease_factor: self.ease_factor + 0.15,
                    status: SrsStatus::Review,
                    lapses: self.lapses,
                    due_date: now_ms + interval as i64 * DAY_MS,
                    last_reviewed,
                    last_rating,
                    last_mistake_date: self.last_mistake_date,
                    introduced_at,
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Now in milliseconds, but an arbitrary number for tests.
    const NOW_MS: i64 = 1_000;

    #[test]
    fn new_card_is_new_and_due_now() {
        let card = CardState::new(NOW_MS);

        assert_eq!(card.status, SrsStatus::New);
        assert_eq!(card.due_date, NOW_MS);
        assert_eq!(card.interval, 0);
        assert_eq!(card.repetitions, 0);
        assert_eq!(card.lapses, 0);
        assert_eq!(card.ease_factor, DEFAULT_EASE_FACTOR);
        assert_eq!(card.last_reviewed, None);
        assert_eq!(card.last_rating, None);
        assert_eq!(card.last_mistake_date, None);
        assert_eq!(card.introduced_at, None);
    }

    mod first_reviews {
        use super::*;

        #[test]
        fn good_on_first_review_is_1_day() {
            let card = CardState::new(NOW_MS);

            let card = card.process_review(SrsRating::Good, NOW_MS).unwrap();

            // SM-2's fixed first interval: the card is due the next day.
            assert_eq!(card.interval, 1);
        }

        #[test]
        fn again_on_first_review_is_1_hour() {
            let card = CardState::new(NOW_MS);

            let card = card.process_review(SrsRating::Again, NOW_MS).unwrap();

            // lingua_srs: a failed card comes back in 1 hour.
            assert_eq!(card.due_date - NOW_MS, HOUR_MS);
        }

        #[test]
        fn first_review_does_not_accept_easy_or_hard() {
            let card = CardState::new(NOW_MS);
            assert_eq!(
                card.process_review(SrsRating::Easy, NOW_MS).unwrap_err(),
                ReviewError::RatingNotOffered
            );
            assert_eq!(
                card.process_review(SrsRating::Hard, NOW_MS).unwrap_err(),
                ReviewError::RatingNotOffered
            );
        }
    }

    #[test]
    fn good_interval_second_review_is_6_days() {
        let card = CardState::new(NOW_MS);

        // Process a review in succession without waiting for the time now to
        // tick.
        let card = card.process_review(SrsRating::Good, NOW_MS).unwrap();
        let card = card.process_review(SrsRating::Good, NOW_MS).unwrap();

        // SM-2's fixed second interval: 6 days, not a multiple of the first.
        assert_eq!(card.interval, 6);
    }

    #[test]
    fn good_interval_grows_by_ease() {
        let mut card = CardState::new(NOW_MS);

        // Repetitions 0 and 1 give the fixed 1 and 6 days; from 2, Good grows
        // the interval by ease.
        card.repetitions = 2;
        card.interval = 6;

        // 6 * 2.5 (the default ease) = 15.
        assert_eq!(card.good_interval(), 15);
    }

    #[test]
    fn good_interval_rounds_half_up() {
        let mut card = CardState::new(NOW_MS);

        // Repetitions 0 and 1 give the fixed 1 and 6 days; from 2, Good grows
        // the interval by ease.
        card.repetitions = 2;
        card.interval = 15;

        // 15 * 2.5 (the default ease) = 37.5, which rounds up to 38.
        assert_eq!(card.good_interval(), 38);
    }
}
