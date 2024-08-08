use std::fmt::Display;

use objc2::rc::Retained;
use objc2_foundation::NSError;

use thiserror::Error;

#[derive(Debug)]
pub struct NSErrorWrapped {
    pub code: isize,
    pub localized_desc: String,
    pub localized_failure_reason: Option<String>,
    pub localized_recovery_suggestion: Option<String>,
}

impl Display for NSErrorWrapped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "code: {}, localized_desc: {}, localized_failure_reason: {:?}, localized_recovery_suggestion: {:?}",
            self.code, self.localized_desc, self.localized_failure_reason, self.localized_recovery_suggestion
        )
    }
}

/// CoreMLError is a struct that wraps NSError in a memory-safe way.
/// It is used to return errors from CoreML methods.
#[derive(Error, Debug)]
pub enum CoreMLError {
    #[error("Value for u32 was larger than i32::MAX. This is a limitation of CoreML.")]
    U32ValueTooLarge,
    #[error("NSError: {0}")]
    NSError(NSErrorWrapped),
}

impl From<Retained<NSError>> for CoreMLError {
    fn from(ns_error: Retained<NSError>) -> Self {
        let code = ns_error.code();

        let localized_desc = ns_error.localizedDescription().to_string();

        // SAFETY: This follows the rough guidance of the objc2 crate for marking
        // a method as safe.
        //
        // 1. No raw pointers.
        // 2. No combinatorial arguments (i.e. variadic arguments that rely on each other).
        // 3. No known exceptions based on input.
        let localized_failure_reason =
            unsafe { ns_error.localizedFailureReason() }.map(|s| s.to_string());

        // SAFETY: This follows the rough guidance of the objc2 crate for marking
        // a method as safe.
        //
        // 1. No raw pointers.
        // 2. No combinatorial arguments (i.e. variadic arguments that rely on each other).
        // 3. No known exceptions based on input.

        let localized_recovery_suggestion =
            unsafe { ns_error.localizedRecoverySuggestion() }.map(|s| s.to_string());

        CoreMLError::NSError(NSErrorWrapped {
            code,
            localized_desc,
            localized_failure_reason,
            localized_recovery_suggestion,
        })
    }
}
