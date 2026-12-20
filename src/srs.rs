mod card_state;
mod error;
mod fsrs;
mod sm2;

pub use card_state::*;
pub use error::*;
pub use fsrs::{FSRSError, MemoryState};
pub use sm2::SM2State;

/// How well the learner remembered a card, from worst to best.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrsRating {
    /// Forgot it.
    ///
    /// The card starts over: the study session repeats it soon, interleaved
    /// with other cards, and it is due again in 1 hour. A card that had been
    /// learned also counts a lapse.
    ///
    /// Only the first Again in a session counts a lapse: repeats in the same
    /// session count none. A repeated card leaves the session once answered
    /// Good (Hard and Easy are disabled), except the last one left, which is
    /// not repeated so that the session can end.
    ///
    /// SM-2: a card that had been learned also loses ease; repeats in the same
    /// session take none.
    ///
    /// FSRS: the card's stability and difficulty update from the time since
    /// its last review.
    Again,
    /// Remembered it with difficulty.
    ///
    /// Due again in 12 hours, whatever the algorithm would give. Not offered
    /// on a New card.
    ///
    /// SM-2: the card loses some ease. The hidden interval the next review
    /// grows from becomes about 1.2 times the last one, shorter than Good's.
    ///
    /// FSRS: the card's stability and difficulty still update.
    Hard,
    /// Remembered it.
    ///
    /// SM-2: the interval grows: 1 day, then 6 days, then about the last
    /// interval times the ease factor.
    ///
    /// FSRS: due when recall is predicted to drop to [`DESIRED_RETENTION`]. At
    /// 0.9 that is the card's new stability in days: about 2.3 days for a New
    /// card.
    Good,
    /// Remembered it without effort.
    ///
    /// Due later than Good. Not offered on a New card.
    ///
    /// SM-2: 4 days, then 10 days, then about 1.3 times what Good would give,
    /// and the card gains ease.
    ///
    /// FSRS: its Easy interval, but at least a day longer than Good and at
    /// least 2 days.
    Easy,
}

/// Where a card is in its life.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrsStatus {
    /// Never studied.
    New,
    /// Rated Again and not yet answered right since, or failed on first sight.
    Learning,
    /// Answered right at least once and scheduled days ahead.
    Review,
}

/// The ease factor a new card starts with.
// SM-2 (1990): "With all items associate an E-Factor equal to 2.5". The SM-2
// text gives no reason.
// Speculation: a middle value for a card of unknown difficulty, which the
// grades then move either way.
pub const DEFAULT_EASE_FACTOR: f32 = 2.5;

/// FSRS-6: The probability of recall FSRS aims for when a card comes due:
/// 0.9 schedules it when recall is predicted to drop to 90%.
pub const DESIRED_RETENTION: f32 = 0.9;
