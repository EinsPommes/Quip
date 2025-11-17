use clap::Parser;
use quip::{PasswordGenerator, PasswordConfig, calculate_entropy, estimate_crack_time, SecurityLevel, CharsetBuilder};
use std::process;

/// Quip - A fast, secure password generator for the terminal
#[derive(Parser, Clone)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Length of the password
    #[arg(short, long, default_value_t = 16)]
    length: usize,

    /// Exclude uppercase letters
    #[arg(long)]
    no_uppercase: bool,

    /// Exclude lowercase letters  
    #[arg(long)]
    no_lowercase: bool,

    /// Exclude numbers
    #[arg(long)]
    no_numbers: bool,

    /// Exclude symbols
    #[arg(long)]
    no_symbols: bool,

    /// Use only safe symbols (no ambiguous characters)
    #[arg(long)]
    safe_symbols: bool,

    /// Exclude ambiguous characters (0, O, l, I, etc.)
    #[arg(long)]
    no_ambiguous: bool,

    /// Number of passwords to generate
    #[arg(short, long, default_value_t = 1)]
    count: usize,

    /// Require at least one digit
    #[arg(long)]
    require_digit: bool,

    /// Require at least one uppercase letter
    #[arg(long)]
    require_uppercase: bool,

    /// Require at least one symbol
    #[arg(long)]
    require_symbol: bool,

    /// Show detailed security analysis
    #[arg(long)]
    verbose: bool,
}

impl From<Args> for PasswordConfig {
    fn from(args: Args) -> Self {
        PasswordConfig {
            length: args.length,
            count: args.count,
            include_uppercase: !args.no_uppercase,
            include_lowercase: !args.no_lowercase,
            include_numbers: !args.no_numbers,
            include_symbols: !args.no_symbols,
            safe_symbols_only: args.safe_symbols,
            exclude_ambiguous: args.no_ambiguous,
            require_digit: args.require_digit,
            require_uppercase: args.require_uppercase,
            require_symbol: args.require_symbol,
        }
    }
}

fn main() {
    let args = Args::parse();
    let config = PasswordConfig::from(args.clone());
    
    // Validate configuration
    if let Err(e) = config.validate() {
        eprintln!("Error: {}", e);
        process::exit(1);
    }

    // Create generator and charset for analysis
    let mut generator = PasswordGenerator::new();
    let mut charset_builder = CharsetBuilder::new();
    
    let charset = match charset_builder.build(
        config.include_uppercase,
        config.include_lowercase,
        config.include_numbers,
        config.include_symbols,
        config.safe_symbols_only,
        config.exclude_ambiguous,
    ) {
        Ok(charset) => charset,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    };

    // Calculate security metrics
    let entropy = calculate_entropy(charset.len(), config.length);
    let security_level = SecurityLevel::from_entropy(entropy);
    let crack_time = estimate_crack_time(entropy);

    // Display header with security information
    display_header(&config, charset.len(), entropy, &crack_time, args.verbose);

    // Generate and display passwords
    match generator.generate_multiple(&config) {
        Ok(passwords) => {
            for (i, password) in passwords.iter().enumerate() {
                if config.count > 1 {
                    println!("Password {}: {}", i + 1, password);
                } else {
                    println!("Generated password: {}", password);
                }
            }
        }
        Err(e) => {
            eprintln!("Error generating passwords: {}", e);
            process::exit(1);
        }
    }

    // Display security assessment
    println!("\n{}", security_level.message());
}

/// Display application header with security information
fn display_header(config: &PasswordConfig, charset_size: usize, entropy: f64, crack_time: &str, verbose: bool) {
    println!("🔐 Quip - Password Generator");
    println!("============================");
    println!("Length: {} characters", config.length);
    
    if verbose {
        println!("Configuration:");
        println!("  • Uppercase: {}", if config.include_uppercase { "✓" } else { "✗" });
        println!("  • Lowercase: {}", if config.include_lowercase { "✓" } else { "✗" });
        println!("  • Numbers: {}", if config.include_numbers { "✓" } else { "✗" });
        println!("  • Symbols: {}", if config.include_symbols { "✓" } else { "✗" });
        if config.exclude_ambiguous {
            println!("  • Ambiguous chars excluded");
        }
        if config.safe_symbols_only {
            println!("  • Safe symbols only");
        }
        println!();
    }
    
    println!("Charset size: {} characters", charset_size);
    println!("Entropy: {:.1} bits", entropy);
    println!("Estimated crack time: {}", crack_time);
    println!();
}
