use crate::srs::fsrs::FSRSError;

/// Why the engine refused a review or FSRS internal errors.
#[cfg_attr(feature = "uniffi", derive(uniffi::Error))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewError {
    /// The card does not offer this rating: a New card offers only Again
    /// and Good.
    RatingNotOffered,
    // Errors inherited from FSRS.
    /// FSRSError::InvalidInput
    FsrsInvalidInput,
}

impl std::fmt::Display for ReviewError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReviewError::RatingNotOffered => f.write_str("the card does not offer this rating"),
            ReviewError::FsrsInvalidInput => f.write_str("fsrs: invalid input"),
        }
    }
}

impl std::error::Error for ReviewError {}

#[cfg(feature = "wasm")]
impl From<ReviewError> for wasm_bindgen::JsValue {
    fn from(value: ReviewError) -> Self {
        wasm_bindgen::JsError::from(value).into()
    }
}

impl From<FSRSError> for ReviewError {
    fn from(value: FSRSError) -> Self {
        match value {
            FSRSError::InvalidInput => ReviewError::FsrsInvalidInput,
        }
    }
}
