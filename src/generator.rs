//! High-performance password generator implementation
//! 
//! This module provides an efficient password generator with minimal allocations
//! and optimized algorithms for various password requirements.

use crate::charset::CharsetBuilder;
use crate::error::{QuipError, Result};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha20Rng;

/// Configuration for password generation
#[derive(Debug, Clone)]
pub struct PasswordConfig {
    pub length: usize,
    pub count: usize,
    pub include_uppercase: bool,
    pub include_lowercase: bool,
    pub include_numbers: bool,
    pub include_symbols: bool,
    pub safe_symbols_only: bool,
    pub exclude_ambiguous: bool,
    pub require_digit: bool,
    pub require_uppercase: bool,
    pub require_symbol: bool,
}

impl Default for PasswordConfig {
    fn default() -> Self {
        Self {
            length: 16,
            count: 1,
            include_uppercase: true,
            include_lowercase: true,
            include_numbers: true,
            include_symbols: true,
            safe_symbols_only: false,
            exclude_ambiguous: false,
            require_digit: false,
            require_uppercase: false,
            require_symbol: false,
        }
    }
}

impl PasswordConfig {
    /// Validate the configuration for consistency
    pub fn validate(&self) -> Result<()> {
        if self.length == 0 {
            return Err(QuipError::InvalidLength);
        }
        if self.count == 0 {
            return Err(QuipError::InvalidCount);
        }

        // Check for requirement conflicts
        if self.require_digit && !self.include_numbers {
            return Err(QuipError::ConfigConflict(
                "Cannot require digits while excluding numbers".to_string()
            ));
        }
        if self.require_uppercase && !self.include_uppercase {
            return Err(QuipError::ConfigConflict(
                "Cannot require uppercase while excluding uppercase letters".to_string()
            ));
        }
        if self.require_symbol && !self.include_symbols {
            return Err(QuipError::ConfigConflict(
                "Cannot require symbols while excluding symbols".to_string()
            ));
        }

        Ok(())
    }
}

/// High-performance password generator
pub struct PasswordGenerator {
    rng: ChaCha20Rng,
    charset_builder: CharsetBuilder,
    buffer: Vec<u8>,
}

impl PasswordGenerator {
    /// Create a new password generator with cryptographically secure RNG
    pub fn new() -> Self {
        Self {
            rng: ChaCha20Rng::from_entropy(),
            charset_builder: CharsetBuilder::new(),
            buffer: Vec::with_capacity(128),
        }
    }

    /// Generate a single password as bytes (more efficient)
    pub fn generate_bytes(&mut self, config: &PasswordConfig) -> Result<Vec<u8>> {
        config.validate()?;
        
        let charset = self.charset_builder.build(
            config.include_uppercase,
            config.include_lowercase,
            config.include_numbers,
            config.include_symbols,
            config.safe_symbols_only,
            config.exclude_ambiguous,
        )?;

        // Clone charset to avoid borrowing issues
        let charset_vec = charset.to_vec();
        
        self.buffer.clear();
        self.buffer.reserve(config.length);

        // Add required characters first
        self.add_required_chars(config, &charset_vec)?;

        // Fill remaining length with random characters
        while self.buffer.len() < config.length {
            let idx = self.rng.gen_range(0..charset_vec.len());
            self.buffer.push(charset_vec[idx]);
        }

        // Shuffle the password to avoid predictable patterns
        let mut result = self.buffer.clone();
        self.shuffle_bytes(&mut result);

        Ok(result)
    }

    /// Generate a single password as String
    pub fn generate(&mut self, config: &PasswordConfig) -> Result<String> {
        let bytes = self.generate_bytes(config)?;
        Ok(String::from_utf8(bytes).expect("Invalid UTF-8 in password"))
    }

    /// Generate multiple passwords efficiently
    pub fn generate_multiple(&mut self, config: &PasswordConfig) -> Result<Vec<String>> {
        config.validate()?;
        
        let mut passwords = Vec::with_capacity(config.count);
        for _ in 0..config.count {
            passwords.push(self.generate(config)?);
        }
        Ok(passwords)
    }

    /// Add required character types to ensure password meets requirements
    fn add_required_chars(&mut self, config: &PasswordConfig, charset: &[u8]) -> Result<()> {
        if config.require_digit && config.include_numbers {
            let digits: Vec<u8> = charset.iter()
                .copied()
                .filter(|&c| c.is_ascii_digit())
                .collect();
            if !digits.is_empty() {
                let idx = self.rng.gen_range(0..digits.len());
                self.buffer.push(digits[idx]);
            }
        }

        if config.require_uppercase && config.include_uppercase {
            let uppercase: Vec<u8> = charset.iter()
                .copied()
                .filter(|&c| c.is_ascii_uppercase())
                .collect();
            if !uppercase.is_empty() {
                let idx = self.rng.gen_range(0..uppercase.len());
                self.buffer.push(uppercase[idx]);
            }
        }

        if config.require_symbol && config.include_symbols {
            let symbols: Vec<u8> = charset.iter()
                .copied()
                .filter(|&c| !c.is_ascii_alphanumeric())
                .collect();
            if !symbols.is_empty() {
                let idx = self.rng.gen_range(0..symbols.len());
                self.buffer.push(symbols[idx]);
            }
        }

        Ok(())
    }

    /// Efficient in-place shuffle using Fisher-Yates algorithm
    #[inline]
    fn shuffle_bytes(&mut self, bytes: &mut [u8]) {
        for i in (1..bytes.len()).rev() {
            let j = self.rng.gen_range(0..=i);
            bytes.swap(i, j);
        }
    }
}

impl Default for PasswordGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = PasswordConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_invalid_length() {
        let mut config = PasswordConfig::default();
        config.length = 0;
        assert!(matches!(config.validate(), Err(QuipError::InvalidLength)));
    }

    #[test]
    fn test_password_generation() {
        let mut generator = PasswordGenerator::new();
        let config = PasswordConfig::default();
        let password = generator.generate(&config).unwrap();
        assert_eq!(password.len(), 16);
    }

    #[test]
    fn test_multiple_passwords() {
        let mut generator = PasswordGenerator::new();
        let mut config = PasswordConfig::default();
        config.count = 5;
        let passwords = generator.generate_multiple(&config).unwrap();
        assert_eq!(passwords.len(), 5);
    }

    #[test]
    fn test_required_characters() {
        let mut generator = PasswordGenerator::new();
        let mut config = PasswordConfig::default();
        config.require_digit = true;
        config.require_uppercase = true;
        config.require_symbol = true;
        
        for _ in 0..10 {
            let password = generator.generate(&config).unwrap();
            assert!(password.chars().any(|c| c.is_ascii_digit()));
            assert!(password.chars().any(|c| c.is_ascii_uppercase()));
            assert!(password.chars().any(|c| !c.is_ascii_alphanumeric()));
        }
    }
}