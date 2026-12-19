use crate::{SrsRating, SrsStatus};

/// A card's state from the earlier SM-2 engine, which lingua_srs uses, kept
/// so apps can convert saved cards with [`crate::sm2_to_card_state`].
///
/// Times are UTC epoch milliseconds.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Debug, Clone, PartialEq)]
pub struct SM2State {
    /// The interval in days that the next review grows from.
    ///
    /// SM-2: `I(n−1)`, the last interval.
    pub interval: u32,
    /// Reviews answered right since the card was last rated Again.
    ///
    /// SM-2: `n`. It decides whether the next interval is the fixed 1 day,
    /// the fixed 6 days, or `interval × EF`.
    pub repetitions: u32,
    /// How fast the interval grows; never below `MIN_EASE_FACTOR` (= 1.3).
    ///
    /// SM-2: `EF`, the multiplier.
    pub ease_factor: f32,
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
