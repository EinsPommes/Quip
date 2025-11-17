//! Quip - A secure, efficient password generator
//! 
//! This crate provides a fast, memory-efficient password generator with configurable
//! character sets and security options.

pub mod generator;
pub mod charset;
pub mod security;
pub mod error;

pub use generator::{PasswordGenerator, PasswordConfig};
pub use charset::CharsetBuilder;
pub use security::{calculate_entropy, estimate_crack_time, SecurityLevel};
pub use error::{QuipError, Result};