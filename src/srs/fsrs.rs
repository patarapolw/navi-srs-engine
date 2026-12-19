// Adapted from fsrs-rs (https://github.com/open-spaced-repetition/fsrs-rs) at commit dfb357e:
// src/dataset.rs, src/error.rs, src/inference.rs, src/inference_v6.rs, src/model.rs,
// src/model_v6.rs and src/simulation.rs.
// Copyright (c) 2023, Open Spaced Repetition. Used under the BSD 3-Clause License, whose notice
// and disclaimer are in LICENSE-fsrs-rs at the repository root.

/// Represents the memory state of an item in the FSRS system.
///
/// Adapted from fsrs-rs `src/inference.rs`.
pub struct MemoryState {
    /// The stability of the memory state.
    ///
    /// fsrs-rs also has `stability_fast`, used only by FSRS-7, so it is left out here.
    pub stability: f32,
    /// The difficulty of the memory state.
    pub difficulty: f32,
}

/// Adapted from fsrs-rs `src/dataset.rs`.
pub struct FSRSReview {
    /// 1-4.
    pub rating: u32,
    /// The number of days that passed (can be fractional).
    /// # Warning
    /// `delta_t` for an item's first (initial) review must be 0.
    pub delta_t: f32,
}

/// Represents an error that can occur during FSRS operations.
///
/// Adapted from fsrs-rs `src/error.rs`.
#[derive(Debug, PartialEq)]
pub enum FSRSError {
    InvalidInput,
}

// Adapted from fsrs-rs `src/simulation.rs`.
pub(crate) const S_MIN: f32 = 0.0001;
pub(crate) const S_MAX: f32 = 36500.0;
pub(crate) const D_MIN: f32 = 1.0;
pub(crate) const D_MAX: f32 = 10.0;

/// Adapted from fsrs-rs `src/inference_v6.rs`.
pub const FSRS6_DEFAULT_DECAY: f32 = 0.1542;

/// Adapted from fsrs-rs `src/inference_v6.rs`.
pub static FSRS6_DEFAULT_PARAMETERS: [f32; 21] = [
    0.212,
    1.2931,
    2.3065,
    8.2956,
    6.4133,
    0.8334,
    3.0194,
    0.001,
    1.8722,
    0.1666,
    0.796,
    1.4835,
    0.0614,
    0.2629,
    1.6483,
    0.6014,
    1.8729,
    0.5425,
    0.0912,
    0.0658,
    FSRS6_DEFAULT_DECAY,
];

/// FSRS base model.
///
/// Adapted from fsrs-rs `src/model.rs`.
pub struct FSRS {}

impl FSRS {
    #[inline]
    pub(crate) fn power_forgetting_curve_for_state(&self, t: f32, state: MemoryState) -> f32 {
        model_v6::power_forgetting_curve_scalar(&FSRS6_DEFAULT_PARAMETERS, t, state.stability)
    }

    #[inline]
    pub(crate) fn power_forgetting_curve(&self, t: f32, stability: f32) -> f32 {
        self.power_forgetting_curve_for_state(
            t,
            MemoryState {
                stability,
                difficulty: 5.0,
            },
        )
    }

    #[inline]
    pub fn next_interval_for_state(&self, state: MemoryState, desired_retention: f32) -> f32 {
        model_v6::next_interval_scalar(
            &FSRS6_DEFAULT_PARAMETERS,
            state.stability,
            desired_retention,
        )
    }

    pub fn interval_at_retrievability(&self, state: MemoryState, target: f32) -> f32 {
        self.next_interval_for_state(state, target.clamp(0.0001, 0.9999))
    }

    pub(crate) fn step(
        &self,
        delta_t: f32,
        rating: u32,
        state: MemoryState,
        nth: usize,
    ) -> MemoryState {
        let last = MemoryState {
            stability: state.stability.clamp(S_MIN, S_MAX),
            difficulty: state.difficulty.clamp(D_MIN, D_MAX),
        };
        let mut next =
            model_v6::next_state_scalar(&FSRS6_DEFAULT_PARAMETERS, &last, delta_t, rating);
        if nth == 0 && state.stability == 0.0 {
            let rating = rating.clamp(1, 4);
            next.stability = self.init_stability(rating).clamp(S_MIN, S_MAX);
            next.difficulty = self.init_difficulty(rating).clamp(D_MIN, D_MAX);
        }
        if rating == 0 { last } else { next }
    }

    pub(crate) fn init_state_from_first_review(&self, review: &FSRSReview) -> MemoryState {
        if review.rating == 0 {
            MemoryState {
                stability: S_MIN,
                difficulty: D_MIN,
            }
        } else {
            let rating = review.rating.clamp(1, 4);
            let stability = self.init_stability(rating).clamp(S_MIN, S_MAX);
            MemoryState {
                stability,
                difficulty: self.init_difficulty(rating).clamp(D_MIN, D_MAX),
            }
        }
    }

    pub(crate) fn forward_reviews(
        &self,
        reviews: &[FSRSReview],
        starting_state: Option<MemoryState>,
    ) -> MemoryState {
        let (mut state, start_index) = if let Some(state) = starting_state {
            (state, 0)
        } else if reviews.is_empty() {
            (
                MemoryState {
                    stability: 0.0,
                    difficulty: 0.0,
                },
                0,
            )
        } else {
            (self.init_state_from_first_review(&reviews[0]), 1)
        };
        for (index, review) in reviews.iter().enumerate().skip(start_index) {
            state = self.step(review.delta_t, review.rating, state, index);
        }
        state
    }

    pub(crate) fn memory_state_from_sm2_inner(
        &self,
        ease_factor: f32,
        interval: f32,
        sm2_retention: f32,
    ) -> Result<MemoryState, FSRSError> {
        model_v6::memory_state_from_sm2_scalar(
            &FSRS6_DEFAULT_PARAMETERS,
            ease_factor,
            interval,
            sm2_retention,
        )
    }

    pub(crate) fn scale_memory_state_to_interval_inner(
        &self,
        state: MemoryState,
        interval: f32,
        retention: f32,
    ) -> Result<MemoryState, FSRSError> {
        model_v6::scale_memory_state_to_interval_scalar(
            &FSRS6_DEFAULT_PARAMETERS,
            state,
            interval,
            retention,
        )
    }

    #[inline]
    pub(crate) fn init_stability(&self, rating: u32) -> f32 {
        FSRS6_DEFAULT_PARAMETERS[rating.saturating_sub(1).min(3) as usize]
    }

    #[inline]
    pub(crate) fn init_difficulty(&self, rating: u32) -> f32 {
        model_v6::init_difficulty_scalar(&FSRS6_DEFAULT_PARAMETERS, rating as usize)
    }
}

/// FSRS-6 model.
///
/// Adapted from fsrs-rs `src/model_v6.rs`.
mod model_v6 {
    use super::*;

    #[inline]
    pub(crate) fn power_forgetting_curve_scalar(w: &[f32], t: f32, s: f32) -> f32 {
        let s = s.max(super::S_MIN);
        let decay = -w[20];
        let factor = 0.9f32.powf(1.0 / decay) - 1.0;
        let t = t.max(0.0).round();
        (t / s).mul_add(factor, 1.0).powf(decay)
    }

    #[inline]
    pub(crate) fn next_interval_scalar(w: &[f32], stability: f32, desired_retention: f32) -> f32 {
        let stability = stability.max(super::S_MIN);
        let desired_retention = desired_retention.clamp(0.0001, 0.9999);
        let decay = -w[20];
        let factor = 0.9f32.powf(1.0 / decay) - 1.0;
        (stability / factor * (desired_retention.powf(1.0 / decay) - 1.0)).clamp(0.0, super::S_MAX)
    }

    pub(crate) fn next_state_scalar(
        w: &[f32],
        state: &MemoryState,
        delta_t: f32,
        rating: u32,
    ) -> MemoryState {
        let rating = rating.clamp(1, 4) as usize;
        let delta_t = delta_t.max(0.0).round();
        let s = state.stability.clamp(super::S_MIN, super::S_MAX);
        let d = state.difficulty.clamp(super::D_MIN, super::D_MAX);
        let r = power_forgetting_curve_scalar(w, delta_t, s);
        let stability = if delta_t == 0.0 {
            stability_short_term_scalar(w, s, rating)
        } else if rating == 1 {
            stability_after_failure_scalar(w, s, r, d)
        } else {
            stability_after_success_scalar(w, s, r, d, rating)
        };
        MemoryState {
            stability,
            difficulty: next_difficulty_scalar(w, d, rating),
        }
    }

    pub(crate) fn memory_state_from_sm2_scalar(
        w: &[f32],
        ease_factor: f32,
        interval: f32,
        sm2_retention: f32,
    ) -> Result<MemoryState, FSRSError> {
        let decay = -w[20];
        let factor = 0.9f32.powf(1.0 / decay) - 1.0;
        let stability =
            interval.max(super::S_MIN) * factor / (sm2_retention.powf(1.0 / decay) - 1.0);
        let difficulty = 11.0
            - (ease_factor - 1.0)
                / (w[8].exp() * stability.powf(-w[9]) * ((1.0 - sm2_retention) * w[10]).exp_m1());
        if !stability.is_finite() || !difficulty.is_finite() {
            Err(FSRSError::InvalidInput)
        } else {
            Ok(MemoryState {
                stability,
                difficulty: difficulty.clamp(super::D_MIN, super::D_MAX),
            })
        }
    }

    /// Stability whose forgetting curve reaches `retention` at `interval`, clamped to the
    /// model's stability bounds. `difficulty` is kept (clamped).
    pub(crate) fn scale_memory_state_to_interval_scalar(
        w: &[f32],
        shape: MemoryState,
        interval: f32,
        retention: f32,
    ) -> Result<MemoryState, FSRSError> {
        if !interval.is_finite()
            || !retention.is_finite()
            || !(0.0..1.0).contains(&retention)
            || !shape.difficulty.is_finite()
            || !shape.stability.is_finite()
            || shape.stability <= 0.0
        {
            return Err(FSRSError::InvalidInput);
        }
        let decay = -w[20];
        let factor = 0.9f32.powf(1.0 / decay) - 1.0;
        let stability = interval.max(super::S_MIN) * factor / (retention.powf(1.0 / decay) - 1.0);
        if !stability.is_finite() {
            return Err(FSRSError::InvalidInput);
        }
        let stability = stability.clamp(super::S_MIN, super::S_MAX);
        Ok(MemoryState {
            stability,
            difficulty: shape.difficulty.clamp(super::D_MIN, super::D_MAX),
        })
    }

    pub(crate) fn stability_short_term_scalar(w: &[f32], s: f32, rating: usize) -> f32 {
        let sinc = (w[17] * (rating as f32 - 3.0 + w[18])).exp() * s.powf(-w[19]);
        let new_s = s * if rating >= 2 { sinc.max(1.0) } else { sinc };
        new_s.clamp(super::S_MIN, super::S_MAX)
    }

    pub(crate) fn stability_after_failure_scalar(w: &[f32], s: f32, r: f32, d: f32) -> f32 {
        let new_s_min = s / (w[17] * w[18]).exp();
        let new_s =
            w[11] * d.powf(-w[12]) * ((s + 1.0).powf(w[13]) - 1.0) * ((1.0 - r) * w[14]).exp();
        new_s.min(new_s_min).clamp(super::S_MIN, super::S_MAX)
    }

    pub(crate) fn stability_after_success_scalar(
        w: &[f32],
        s: f32,
        r: f32,
        d: f32,
        rating: usize,
    ) -> f32 {
        let hard_penalty = if rating == 2 { w[15] } else { 1.0 };
        let easy_bonus = if rating == 4 { w[16] } else { 1.0 };
        (s * (w[8].exp()
            * (11.0 - d)
            * s.powf(-w[9])
            * (((1.0 - r) * w[10]).exp() - 1.0)
            * hard_penalty
            * easy_bonus
            + 1.0))
            .clamp(super::S_MIN, super::S_MAX)
    }

    pub(crate) fn next_difficulty_scalar(w: &[f32], d: f32, rating: usize) -> f32 {
        let delta_d = -w[6] * (rating as f32 - 3.0);
        let new_d = d + ((10.0 - d) / 9.0) * delta_d;
        mean_reversion_scalar(w, init_difficulty_scalar(w, 4), new_d)
            .clamp(super::D_MIN, super::D_MAX)
    }

    pub(crate) fn init_difficulty_scalar(w: &[f32], rating: usize) -> f32 {
        w[4] - (w[5] * rating.saturating_sub(1) as f32).exp() + 1.0
    }

    pub(crate) fn mean_reversion_scalar(w: &[f32], init: f32, current: f32) -> f32 {
        w[7] * init + (1.0 - w[7]) * current
    }
}
