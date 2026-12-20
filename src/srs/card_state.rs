use crate::{
    DESIRED_RETENTION, ReviewError,
    srs::{
        fsrs::{self, FSRS},
        sm2::{MIN_EASE_FACTOR, SM2State},
    },
};

use super::{SrsRating, SrsStatus};

const HOUR_MS: i64 = 60 * 60 * 1000;
const DAY_MS: i64 = 24 * HOUR_MS;

/// How soon a card rated Again comes back.
/// lingua_srs: 1 hour.
const AGAIN_DELAY_MS: i64 = HOUR_MS;
/// How soon a card rated Hard comes back.
/// lingua_srs (#44): 12 hours, whatever the interval.
///
/// `pub(super)` is required for rustdoc at [`super::sm2::SM2State::hard_interval`]
pub(super) const HARD_DELAY_MS: i64 = 12 * HOUR_MS;

#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CardSRSState {
    /// SM2 next interval calculator and stored internals.
    SM2(SM2State),
    /// FSRS next interval calculator and stored internals.
    FSRS(fsrs::MemoryState),
}

impl Default for CardSRSState {
    fn default() -> Self {
        Self::SM2(SM2State::default())
    }
}

/// The scheduling state of one card: everything the engine needs to schedule
/// its next review. App data such as the card's id or notes stays in the app.
///
/// Times are UTC epoch milliseconds.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Debug, Clone, PartialEq)]
pub struct CardState {
    /// SRS next interval calculator and stored internals.
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub srs_state: CardSRSState,
    /// Whether the card was rated Again and has not been answered right since:
    /// it is in the 1 h relearning step. Again sets it; Hard, Good and Easy clear it.
    pub is_relearning: bool,
    /// Where the card is in its life.
    ///
    /// Scheduling:
    /// - An Again on a New card, or on a card still in its relearning step
    ///   ([`Self::is_relearning`]), costs no lapse.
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
    pub due_date: Option<i64>,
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

impl Default for CardState {
    fn default() -> Self {
        CardState {
            srs_state: CardSRSState::default(),
            is_relearning: false,
            status: SrsStatus::New,
            lapses: 0,
            due_date: None,
            last_reviewed: None,
            last_rating: None,
            last_mistake_date: None,
            introduced_at: None,
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl CardState {
    /// Card never studied.
    #[cfg_attr(feature = "wasm", wasm_bindgen(constructor))]
    pub fn new() -> Self {
        Self::default()
    }
}

#[cfg_attr(feature = "uniffi", uniffi::export)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl CardState {
    pub fn sm2_state(&self) -> Option<SM2State> {
        match self.srs_state {
            CardSRSState::SM2(state) => Some(state),
            _ => None,
        }
    }

    pub fn fsrs_state(&self) -> Option<fsrs::MemoryState> {
        match self.srs_state {
            CardSRSState::FSRS(state) => Some(state),
            _ => None,
        }
    }

    pub fn with_sm2_state(&self, state: SM2State) -> CardState {
        CardState {
            srs_state: CardSRSState::SM2(state),
            ..self.clone()
        }
    }

    pub fn with_fsrs_state(&self, state: fsrs::MemoryState) -> CardState {
        CardState {
            srs_state: CardSRSState::FSRS(state),
            ..self.clone()
        }
    }

    /// Converts a card saved by the earlier SM-2 engine. Stability and difficulty
    /// are estimated from its interval and ease, as fsrs-rs
    /// `memory_state_from_sm2` does, assuming the SM-2 schedule kept recall at
    /// [`DESIRED_RETENTION`]. The other fields are copied.
    ///
    /// # Errors
    ///
    /// [`ReviewError::FsrsInvalidInput`] when the SM-2 values give a stability or difficulty
    /// that is not a finite number.
    pub fn convert_sm2_to_fsrs(&self) -> Result<CardState, ReviewError> {
        let sm2 = match self.srs_state {
            CardSRSState::FSRS(_) => return Ok(self.clone()),
            CardSRSState::SM2(sm2) => sm2,
        };

        let sm2_retention = DESIRED_RETENTION;

        let fsrs = FSRS {};
        let memory_state =
            fsrs.memory_state_from_sm2_inner(sm2.ease_factor, sm2.interval as f32, sm2_retention)?;

        Ok(CardState {
            srs_state: CardSRSState::FSRS(memory_state),
            is_relearning: self.status == SrsStatus::Learning && sm2.interval == 0,
            ..self.clone()
        })
    }

    /// Reviews the card with `rating` at `now_ms` and returns the reviewed card.
    /// The card it is called on is unchanged.
    ///
    /// A card on SM-2, the default, follows lingua_srs's SM-2 rules. A card
    /// moved to FSRS-6 with [`Self::convert_sm2_to_fsrs`] updates
    /// [`Self::srs_state`] for every rating, from the time since
    /// [`Self::last_reviewed`], and Good and Easy are due after FSRS's interval
    /// for [`DESIRED_RETENTION`]. Both keep fixed delays for Again (1 hour) and
    /// Hard (12 hours).
    ///
    /// Again on a card that is still relearning brings it back in 1 hour as
    /// usual, but counts no new lapse: a lapse belongs to forgetting a learned
    /// card, not to failing the relearning step. The same goes for a card never
    /// studied before ([`SrsStatus::New`]): failing it on first sight is not
    /// forgetting it, so it becomes [`SrsStatus::Learning`], due in 1 hour, with
    /// no lapse.
    ///
    /// # Errors
    ///
    /// [`ReviewError::RatingNotOffered`] for Hard or Easy on a
    /// [`SrsStatus::New`] card, which offers only Again and Good.
    ///
    /// [`ReviewError::FsrsInvalidInput`] when FSRS computes a stability or difficulty that is
    /// not a finite number, for example from a card loaded with invalid values.
    pub fn process_review(&self, rating: SrsRating, now_ms: i64) -> Result<CardState, ReviewError> {
        // lingua_srs: a card seen for the first time has nothing to judge Hard
        // or Easy against, so its UI offers only Again and Good.
        if self.status == SrsStatus::New && matches!(rating, SrsRating::Hard | SrsRating::Easy) {
            return Err(ReviewError::RatingNotOffered);
        }

        // lingua_srs (#344): nor another lapse.
        // lingua_srs (#424): failing a New card is no lapse either.
        let no_lapse = self.is_relearning || self.status == SrsStatus::New;

        let last_reviewed = Some(now_ms);
        let last_rating = Some(rating);
        let introduced_at = if self.status == SrsStatus::New {
            Some(now_ms)
        } else {
            self.introduced_at
        };

        match self.srs_state {
            CardSRSState::FSRS(memory_state) => {
                let days_elapsed = match self.last_reviewed {
                    Some(last_reviewed) => {
                        ((now_ms - last_reviewed) as f32 / DAY_MS as f32).max(0.0)
                    }
                    None => 0.0,
                };

                let fsrs = FSRS {};
                let next_states = fsrs.next_states_with_elapsed_days(
                    (self.status != SrsStatus::New).then_some(memory_state),
                    DESIRED_RETENTION,
                    days_elapsed,
                )?;

                Ok(match rating {
                    SrsRating::Again => CardState {
                        srs_state: CardSRSState::FSRS(next_states.again.memory),
                        is_relearning: true,
                        status: SrsStatus::Learning,
                        lapses: if no_lapse {
                            self.lapses
                        } else {
                            self.lapses + 1
                        },
                        due_date: Some(now_ms + AGAIN_DELAY_MS),
                        last_reviewed,
                        last_rating,
                        last_mistake_date: Some(now_ms),
                        introduced_at,
                    },
                    SrsRating::Hard => CardState {
                        srs_state: CardSRSState::FSRS(next_states.hard.memory),
                        is_relearning: false,
                        status: SrsStatus::Review,
                        lapses: self.lapses,
                        due_date: Some(now_ms + HARD_DELAY_MS),
                        last_reviewed,
                        last_rating,
                        last_mistake_date: self.last_mistake_date,
                        introduced_at,
                    },
                    SrsRating::Good => {
                        let interval = next_states.good.interval.max(1.0);

                        CardState {
                            srs_state: CardSRSState::FSRS(next_states.good.memory),
                            is_relearning: false,
                            status: SrsStatus::Review,
                            lapses: self.lapses,
                            due_date: Some(now_ms + (interval * DAY_MS as f32) as i64),
                            last_reviewed,
                            last_rating,
                            last_mistake_date: self.last_mistake_date,
                            introduced_at,
                        }
                    }
                    SrsRating::Easy => {
                        let interval = next_states
                            .easy
                            .interval
                            .max(next_states.good.interval + 1.0)
                            .max(2.0);

                        CardState {
                            srs_state: CardSRSState::FSRS(next_states.easy.memory),
                            is_relearning: false,
                            status: SrsStatus::Review,
                            lapses: self.lapses,
                            due_date: Some(now_ms + (interval * DAY_MS as f32) as i64),
                            last_reviewed,
                            last_rating,
                            last_mistake_date: self.last_mistake_date,
                            introduced_at,
                        }
                    }
                })
            }
            CardSRSState::SM2(sm2) => {
                Ok(match rating {
                    // SM-2 (1990): a failed card starts the repetitions over.
                    // Anki: ease −0.2. SM-2 leaves EF unchanged on a failure.
                    SrsRating::Again => {
                        let sm2 = SM2State {
                            interval: 0,
                            repetitions: 0,
                            ease_factor: if no_lapse {
                                sm2.ease_factor
                            } else {
                                MIN_EASE_FACTOR.max(sm2.ease_factor - 0.2)
                            },
                        };

                        CardState {
                            srs_state: CardSRSState::SM2(sm2),
                            is_relearning: true,
                            status: SrsStatus::Learning,
                            lapses: if no_lapse {
                                self.lapses
                            } else {
                                self.lapses + 1
                            },
                            due_date: Some(now_ms + AGAIN_DELAY_MS),
                            last_reviewed,
                            last_rating,
                            last_mistake_date: Some(now_ms),
                            introduced_at,
                        }
                    }
                    // Anki: ease −0.15. SM-2 gives −0.14 for grade 3 (correct with
                    // serious difficulty).
                    SrsRating::Hard => {
                        let sm2 = SM2State {
                            interval: sm2.hard_interval(),
                            repetitions: sm2.repetitions + 1,
                            ease_factor: MIN_EASE_FACTOR.max(sm2.ease_factor - 0.15),
                        };

                        CardState {
                            srs_state: CardSRSState::SM2(sm2),
                            is_relearning: false,
                            status: SrsStatus::Review,
                            lapses: self.lapses,
                            due_date: Some(now_ms + HARD_DELAY_MS),
                            last_reviewed,
                            last_rating,
                            last_mistake_date: self.last_mistake_date,
                            introduced_at,
                        }
                    }
                    // SM-2 (1990): Good leaves the ease unchanged, as SM-2's grade 4.
                    SrsRating::Good => {
                        // Calculate `interval` once, and use it to calculate
                        // `due_date` later.
                        let interval = sm2.good_interval();
                        let sm2 = SM2State {
                            interval,
                            repetitions: sm2.repetitions + 1,
                            ease_factor: sm2.ease_factor,
                        };

                        CardState {
                            srs_state: CardSRSState::SM2(sm2),
                            is_relearning: false,
                            status: SrsStatus::Review,
                            lapses: self.lapses,
                            due_date: Some(now_ms + interval as i64 * DAY_MS),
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
                        let interval = sm2.easy_interval();
                        let sm2 = SM2State {
                            interval,
                            repetitions: sm2.repetitions + 1,
                            ease_factor: sm2.ease_factor + 0.15,
                        };

                        CardState {
                            srs_state: CardSRSState::SM2(sm2),
                            is_relearning: false,
                            status: SrsStatus::Review,
                            lapses: self.lapses,
                            due_date: Some(now_ms + interval as i64 * DAY_MS),
                            last_reviewed,
                            last_rating,
                            last_mistake_date: self.last_mistake_date,
                            introduced_at,
                        }
                    }
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Now in milliseconds, but an arbitrary number for tests.
    const NOW_MS: i64 = 1_000;

    #[test]
    fn new_card_is_new_and_due_now() {
        let card = CardState::default();

        assert_eq!(card.status, SrsStatus::New);
        assert_eq!(card.due_date, None);
        assert!(!card.is_relearning);
        assert_eq!(card.lapses, 0);
        assert_eq!(card.last_reviewed, None);
        assert_eq!(card.last_rating, None);
        assert_eq!(card.last_mistake_date, None);
        assert_eq!(card.introduced_at, None);
    }

    mod first_reviews {
        use super::*;

        fn approx_assert_eq(a: f64, b: f64, delta: f64) {
            assert!((a - b).abs() < delta, "{a} ~!= {b} within {delta}")
        }

        #[test]
        fn good_on_first_review_is_fixed_in_sm2() {
            let card = CardState::default();

            let card = card.process_review(SrsRating::Good, NOW_MS).unwrap();

            // SM-2 (1990): the first interval is 1 day, I(1) = 1.
            approx_assert_eq(
                (card.due_date.unwrap() - NOW_MS) as f64 / DAY_MS as f64,
                1.0,
                0.0001,
            );
        }

        #[test]
        fn good_on_first_review_is_fixed_in_fsrs() {
            let card = CardState::default();
            let card = card.convert_sm2_to_fsrs().unwrap();

            let card = card.process_review(SrsRating::Good, NOW_MS).unwrap();

            // FSRS-6's first Good: stability w[2] = 2.3065 days, and at 0.9 retention
            // the interval equals the stability.
            approx_assert_eq(
                (card.due_date.unwrap() - NOW_MS) as f64 / DAY_MS as f64,
                2.3065,
                0.0001,
            );
        }

        #[test]
        fn again_on_first_review_is_1_hour() {
            let card = CardState::default();

            let card = card.process_review(SrsRating::Again, NOW_MS).unwrap();

            // lingua_srs: a failed card comes back in 1 hour.
            assert_eq!(card.due_date.unwrap() - NOW_MS, HOUR_MS);
        }

        #[test]
        fn first_review_does_not_accept_easy_or_hard() {
            let card = CardState::default();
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
}
