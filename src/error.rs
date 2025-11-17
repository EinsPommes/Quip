//! Error types for Quip password generator

use std::fmt;

/// Main error type for Quip operations
#[derive(Debug, Clone, PartialEq)]
pub enum QuipError {
    /// No valid character set available
    EmptyCharset,
    /// Invalid password length
    InvalidLength,
    /// Invalid count value
    InvalidCount,
    /// Configuration conflict
    ConfigConflict(String),
}

impl fmt::Display for QuipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QuipError::EmptyCharset => write!(f, "No valid character set available. Check your options."),
            QuipError::InvalidLength => write!(f, "Password length must be greater than 0."),
            QuipError::InvalidCount => write!(f, "Password count must be greater than 0."),
            QuipError::ConfigConflict(msg) => write!(f, "Configuration conflict: {}", msg),
        }
    }
}

impl std::error::Error for QuipError {}

/// Result type alias for convenience
pub type Result<T> = std::result::Result<T, QuipError>;