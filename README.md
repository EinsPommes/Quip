# Quip 🔐

**The password generator that doesn't mess around.**

Tired of weak passwords? Need something stronger than "password123"? Quip creates bulletproof passwords faster than you can say "data breach". Built with Rust because your security deserves better than JavaScript.

## Why Quip?

**It's stupid fast** ⚡  
Generates thousands of passwords per second without breaking a sweat.

**Actually secure** 🔒  
Uses military-grade randomness (ChaCha20). NSA approved* (*not really, but it could be).

**Flexible like yoga** 🤸  
Want no confusing characters? Done. Need exactly one symbol? Easy. Hate the letter Q? We got you.

**Tells you how safe you are** 📊  
See exactly how long it would take hackers to crack your password. Spoiler: it's a long time.

## Getting Started

First, you'll need Rust. Don't have it? Get it [here](https://rustup.rs/).

```bash
# Get the code
git clone <your-repo-here>
cd quip/password_generator

# Build it (this might take a minute)
cargo build --release

# Your shiny new password generator is ready!
./target/release/quip
```

## How to Use It

### The Basics

```bash
# Just run it - you'll get a solid 16-character password
./target/release/quip

# Want it longer? Make it longer
./target/release/quip --length 24

# Need a bunch of passwords? We've got bulk pricing
./target/release/quip --count 5
```

### When You Need to Be Picky

```bash
# No confusing characters (goodbye 0, O, l, I and friends)
./target/release/quip --no-ambiguous

# Only the "safe" symbols (because some systems are drama queens)
./target/release/quip --safe-symbols

# Force it to include what you need
./target/release/quip --require-digit --require-uppercase --require-symbol
```

### Mix and Match

```bash
# I hate uppercase letters (who hurt you?)
./target/release/quip --no-uppercase

# Symbols are scary
./target/release/quip --no-symbols

# Just letters and numbers please
./target/release/quip --no-symbols
```

### See the Details

```bash
# Show me EVERYTHING about this password
./target/release/quip --verbose
```

## Real Examples

**The Nuclear Option**
```bash
./target/release/quip --length 32 --require-digit --require-uppercase --require-symbol --no-ambiguous
# Result: pVz[hYCJ|*2^}b8&WRA2_wAY6$fiFZhm
# This would take longer to crack than the universe has existed
```

**The "I Have to Type This" Option**
```bash
./target/release/quip --length 16 --no-symbols --no-ambiguous
# Result: B94kE2eWmnmd
# Still secure, but your fingers won't hate you
```

**The "I Need a Lot" Option**
```bash
./target/release/quip --count 10 --length 20 --verbose
# Generates 10 passwords with full security breakdown
```

## How Strong Is Strong?

Quip tells you exactly how secure your password is:

- **⚠️ Weak** (< 50 bits): Your password is asking to be hacked
- **✓ Fair** (50-80 bits): Good enough for most things
- **✅ Strong** (80-128 bits): Hackers will give up and find easier targets
- **🛡️ Very Strong** (128-256 bits): Even quantum computers will struggle
- **🔒 Quantum-Resistant** (> 256 bits): You're probably being too paranoid, but we respect that

## Under the Hood

Look, most people don't care about this stuff, but if you're curious:

- **generator.rs**: The engine that makes passwords go brrr
- **charset.rs**: Manages what characters to use (surprisingly complex)
- **security.rs**: Does math to tell you how screwed hackers are
- **error.rs**: Makes sure things fail gracefully when they do fail
- **main.rs**: The part you actually interact with

## Does It Actually Work?

Yes. We have 10 different tests that prove it. Want to see?

```bash
cargo test
```

All green? Good. We also have performance benchmarks if you're into that sort of thing.

## All the Options (For the Completionists)

| What | What it does | Default |
|------|-------------|---------|
| `-l, --length` | How long you want it | 16 |
| `-c, --count` | How many you want | 1 |
| `--no-uppercase` | Skip the capital letters | Nope |
| `--no-lowercase` | Skip the small letters | Nope |
| `--no-numbers` | Skip 0-9 | Nope |
| `--no-symbols` | Skip !@#$ and friends | Nope |
| `--safe-symbols` | Only use "nice" symbols | Nope |
| `--no-ambiguous` | Skip confusing characters | Nope |
| `--require-digit` | Must have at least one number | Nope |
| `--require-uppercase` | Must have at least one CAPS | Nope |
| `--require-symbol` | Must have at least one !@#$ | Nope |
| `--verbose` | Show me the math | Nope |

## Contribute

Found a bug? Have an idea? Want to make it even faster? Cool! Just make sure your code doesn't break anything and follows Rust best practices. We're not picky, but we're not sloppy either.

**MIT Licensed** - Do whatever you want with it, just don't blame us if something goes wrong.
