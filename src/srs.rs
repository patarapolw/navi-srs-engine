/// How well the learner remembered a card, from worst to best.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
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
    /// Due again in 12 hours, and the card loses some ease.
    Hard,
    /// Remembered it.
    ///
    /// The interval grows: 1 day, then 6 days, then about the last interval
    /// times the ease factor.
    Good,
    /// Remembered it without effort.
    ///
    /// Due later than Good: 4 days, then 10 days, then about 1.3 times what
    /// Good would give. The card also gains ease.
    Easy,
}

/// Where a card is in its life.
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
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
pub const MIN_EASE_FACTOR: f64 = 1.3;

/// The ease factor a new card starts with.
pub const DEFAULT_EASE_FACTOR: f64 = 2.5;

/// The scheduling state of one card: everything the engine needs to schedule
/// its next review. App data such as the card's id or notes stays in the app.
///
/// Times are UTC epoch milliseconds.
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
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
    /// - `lingua_srs` offers only Again and Good on a New card's first
    ///   review, and counts Learning cards as recent mistakes.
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

impl CardState {
    /// A card never studied, due at `now_ms`.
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

#[cfg(test)]
mod tests {}
