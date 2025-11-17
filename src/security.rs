//! Security analysis utilities for password strength assessment

/// Calculate entropy in bits for a given charset and length
#[inline]
pub fn calculate_entropy(charset_size: usize, length: usize) -> f64 {
    length as f64 * (charset_size as f64).log2()
}

/// Estimate crack time based on entropy using realistic assumptions
pub fn estimate_crack_time(entropy: f64) -> String {
    // Realistic assumptions for 2025:
    // - Modern GPUs: ~100 billion SHA256/s
    // - ASIC miners: ~1 trillion attempts/s  
    // - Future quantum: Grover's algorithm (√n speedup)
    const ATTEMPTS_PER_SECOND: f64 = 1e12; // Conservative estimate for worst-case scenario
    
    let total_combinations = 2_f64.powf(entropy);
    let average_time = total_combinations / (2.0 * ATTEMPTS_PER_SECOND);

    format_time_duration(average_time)
}

/// Format time duration in human-readable format
fn format_time_duration(seconds: f64) -> String {
    const MINUTE: f64 = 60.0;
    const HOUR: f64 = 3600.0;
    const DAY: f64 = 86400.0;
    const YEAR: f64 = 31536000.0;

    if seconds < MINUTE {
        format!("{:.1} seconds", seconds)
    } else if seconds < HOUR {
        format!("{:.1} minutes", seconds / MINUTE)
    } else if seconds < DAY {
        format!("{:.1} hours", seconds / HOUR)
    } else if seconds < YEAR {
        format!("{:.1} days", seconds / DAY)
    } else if seconds < YEAR * 100.0 {
        format!("{:.1} years", seconds / YEAR)
    } else {
        format!("{:.2e} years", seconds / YEAR)
    }
}

/// Security level assessment based on entropy
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SecurityLevel {
    Weak,
    Fair,
    Strong,
    VeryStrong,
    QuantumResistant,
}

impl SecurityLevel {
    /// Determine security level from entropy
    pub fn from_entropy(entropy: f64) -> Self {
        if entropy < 50.0 {
            SecurityLevel::Weak
        } else if entropy < 80.0 {
            SecurityLevel::Fair
        } else if entropy < 128.0 {
            SecurityLevel::Strong
        } else if entropy < 256.0 {
            SecurityLevel::VeryStrong
        } else {
            SecurityLevel::QuantumResistant
        }
    }

    /// Get user-friendly message for security level
    pub fn message(&self) -> &'static str {
        match self {
            SecurityLevel::Weak => "⚠️  Warning: Weak password! For modern threats, use at least 50 bits of entropy.",
            SecurityLevel::Fair => "✓ Good password strength for most applications.",
            SecurityLevel::Strong => "✅ Very strong password! Secure against current attacks.",
            SecurityLevel::VeryStrong => "🛡️  Extremely strong password! Quantum-resistant for decades.",
            SecurityLevel::QuantumResistant => "🔒 Ultra-secure password! Quantum-resistant for the foreseeable future.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entropy_calculation() {
        assert_eq!(calculate_entropy(26, 1), (26.0_f64).log2());
        assert_eq!(calculate_entropy(62, 8), 8.0 * (62.0_f64).log2());
    }

    #[test]
    fn test_security_levels() {
        assert_eq!(SecurityLevel::from_entropy(30.0), SecurityLevel::Weak);
        assert_eq!(SecurityLevel::from_entropy(60.0), SecurityLevel::Fair);
        assert_eq!(SecurityLevel::from_entropy(100.0), SecurityLevel::Strong);
        assert_eq!(SecurityLevel::from_entropy(150.0), SecurityLevel::VeryStrong);
        assert_eq!(SecurityLevel::from_entropy(300.0), SecurityLevel::QuantumResistant);
    }
}