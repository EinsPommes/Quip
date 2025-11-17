//! Character set management for password generation
//! 
//! This module provides efficient character set building with minimal allocations.

use crate::error::{QuipError, Result};

/// Character sets for password generation
pub struct Charsets {
    pub uppercase: &'static [u8],
    pub lowercase: &'static [u8],
    pub numbers: &'static [u8],
    pub symbols: &'static [u8],
    pub safe_symbols: &'static [u8],
    pub ambiguous: &'static [u8],
}

impl Charsets {
    /// Create new character sets with predefined values
    pub const fn new() -> Self {
        Self {
            uppercase: b"ABCDEFGHIJKLMNOPQRSTUVWXYZ",
            lowercase: b"abcdefghijklmnopqrstuvwxyz",
            numbers: b"0123456789",
            symbols: b"!@#$%^&*()_+-=[]{}|;:,.<>?",
            safe_symbols: b"!@#$%^&*-_=+",
            ambiguous: b"0O1lI",
        }
    }
}

/// Efficient character set builder using pre-allocated buffers
pub struct CharsetBuilder {
    buffer: Vec<u8>,
    charsets: Charsets,
}

impl CharsetBuilder {
    /// Create a new charset builder with optimal capacity
    pub fn new() -> Self {
        Self {
            buffer: Vec::with_capacity(128), // Optimal size for most use cases
            charsets: Charsets::new(),
        }
    }

    /// Build character set based on configuration flags
    /// Returns a reference to avoid allocations
    pub fn build(
        &mut self,
        include_uppercase: bool,
        include_lowercase: bool,
        include_numbers: bool,
        include_symbols: bool,
        safe_symbols_only: bool,
        exclude_ambiguous: bool,
    ) -> Result<&[u8]> {
        self.buffer.clear();

        // Add character sets based on flags
        if include_uppercase {
            self.add_filtered_chars(self.charsets.uppercase, exclude_ambiguous);
        }
        if include_lowercase {
            self.add_filtered_chars(self.charsets.lowercase, exclude_ambiguous);
        }
        if include_numbers {
            self.add_filtered_chars(self.charsets.numbers, exclude_ambiguous);
        }
        if include_symbols {
            let symbols = if safe_symbols_only {
                self.charsets.safe_symbols
            } else {
                self.charsets.symbols
            };
            self.add_filtered_chars(symbols, exclude_ambiguous);
        }

        if self.buffer.is_empty() {
            return Err(QuipError::EmptyCharset);
        }

        Ok(&self.buffer)
    }

    /// Add characters with optional ambiguous character filtering
    #[inline]
    fn add_filtered_chars(&mut self, chars: &[u8], exclude_ambiguous: bool) {
        if exclude_ambiguous {
            for &ch in chars {
                if !self.charsets.ambiguous.contains(&ch) {
                    self.buffer.push(ch);
                }
            }
        } else {
            self.buffer.extend_from_slice(chars);
        }
    }
}

impl Default for CharsetBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_charset_builder() {
        let mut builder = CharsetBuilder::new();
        let charset = builder.build(true, true, true, false, false, false).unwrap();
        assert_eq!(charset.len(), 62); // 26 + 26 + 10
    }

    #[test]
    fn test_empty_charset() {
        let mut builder = CharsetBuilder::new();
        let result = builder.build(false, false, false, false, false, false);
        assert!(matches!(result, Err(QuipError::EmptyCharset)));
    }

    #[test]
    fn test_ambiguous_filtering() {
        let mut builder = CharsetBuilder::new();
        let charset_with = builder.build(true, false, true, false, false, false).unwrap().to_vec();
        
        let mut builder2 = CharsetBuilder::new(); 
        let charset_without = builder2.build(true, false, true, false, false, true).unwrap().to_vec();
        
        assert!(charset_with.len() > charset_without.len());
    }
}