mod card_state;
mod error;
mod fsrs;

pub use card_state::*;
pub use error::*;
pub use fsrs::*;

/// How well the learner remembered a card, from worst to best.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrsRating {
    /// Forgot it.
    ///
    /// The card starts over: the study session repeats it soon, interleaved
    /// with other cards, and it is due again in 1 hour. A card that had been
    /// learned also loses ease and counts a lapse.
    ///
    /// Only the first rating in a session changes the schedule: repeats in
    /// the same session count no lapse and take no ease. A repeated card
    /// leaves the session once answered Good (Hard and Easy are disabled),
    /// except the last one left, which is not repeated so that the session
    /// can end.
    Again,
    /// Remembered it with difficulty.
    ///
    /// Due again in 12 hours, and the card loses some ease. Not offered on a
    /// New card.
    Hard,
    /// Remembered it.
    ///
    /// The interval grows: 1 day, then 6 days, then about the last interval
    /// times the ease factor.
    Good,
    /// Remembered it without effort.
    ///
    /// Due later than Good: 4 days, then 10 days, then about 1.3 times what
    /// Good would give. The card also gains ease. Not offered on a New card.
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

/// The lowest ease factor a card can reach: failing a card never lowers its
/// ease below this.
// SM-2 (1990): "If EF is less than 1.3 then let EF be 1.3", as items below
// it "were repeated annoyingly often".
pub const MIN_EASE_FACTOR: f64 = 1.3;

/// The ease factor a new card starts with.
// SM-2 (1990): "With all items associate an E-Factor equal to 2.5". The SM-2
// text gives no reason.
// Speculation: a middle value for a card of unknown difficulty, which the
// grades then move either way.
pub const DEFAULT_EASE_FACTOR: f64 = 2.5;
