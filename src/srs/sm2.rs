// Algorithm SM-2 as P. A. Wozniak described it in "Application of a computer to improve the
// results obtained in working with the SuperMemo method" (1990):
// https://super-memory.org/english/ol/sm2.htm
// Written from that description, not copied from SuperMemo code. Where lingua_srs or Anki's
// default settings change SM-2, the comment at that line says so. Only Anki's setting values
// are used, no Anki code.

use crate::DEFAULT_EASE_FACTOR;

/// The lowest ease factor a card can reach: failing a card never lowers its
/// ease below this.
// SM-2 (1990): "If EF is less than 1.3 then let EF be 1.3", as items below
// it "were repeated annoyingly often".
pub(super) const MIN_EASE_FACTOR: f32 = 1.3;

/// A card's state from the earlier SM-2 engine, which lingua_srs uses, kept
/// so apps can convert saved cards with [`crate::srs::CardState::convert_sm2_to_fsrs`].
///
/// Times are UTC epoch milliseconds.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
#[derive(Debug, Clone, Copy, PartialEq)]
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
}

impl Default for SM2State {
    fn default() -> Self {
        Self {
            interval: 0,
            repetitions: 0,
            ease_factor: DEFAULT_EASE_FACTOR,
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl SM2State {
    /// SM2 state for items never studied.
    #[cfg_attr(feature = "wasm", wasm_bindgen(constructor))]
    pub fn new() -> Self {
        Self::default()
    }
}

impl SM2State {
    /// The hidden interval in days that a Hard review gives the card. It is not
    /// shown (Hard always comes back in [`super::card_state::HARD_DELAY_MS`]) but it is what the
    /// next review grows from. It is shorter than [`Self::good_interval`]
    /// whenever possible: it can only equal it when Good is 1 day.
    pub(super) fn hard_interval(&self) -> u32 {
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
    pub(super) fn good_interval(&self) -> u32 {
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
                let grown = (self.interval as f32 * self.ease_factor).round() as u32;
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
    pub(super) fn easy_interval(&self) -> u32 {
        let raw = match self.repetitions + 1 {
            // Anki: 4 days for the first Easy (`graduating_interval_easy: 4`).
            1 => 4,
            // lingua_srs: 10 days for the second Easy, no source.
            // Speculation: the first Easy interval times the starting ease,
            // 4 × 2.5 = 10, following SM-2's 1 → 6.
            2 => 10,
            // Anki: an easy bonus of 1.3 on top of ease
            // (`easy_multiplier: 1.3`).
            _ => (self.interval as f32 * self.ease_factor * 1.3).round() as u32,
        };

        // lingua_srs (#44): Easy is always longer than Good, and at least
        // 2 days.
        2.max(self.good_interval() + 1).max(raw)
    }
}
