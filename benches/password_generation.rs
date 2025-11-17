//! Benchmarks for Quip password generator performance

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use quip::{PasswordGenerator, PasswordConfig};

fn bench_single_password(c: &mut Criterion) {
    let mut generator = PasswordGenerator::new();
    let config = PasswordConfig::default();
    
    c.bench_function("generate_single_password", |b| {
        b.iter(|| {
            generator.generate(black_box(&config)).unwrap()
        })
    });
}

fn bench_multiple_passwords(c: &mut Criterion) {
    let mut generator = PasswordGenerator::new();
    let mut config = PasswordConfig::default();
    config.count = 100;
    
    c.bench_function("generate_100_passwords", |b| {
        b.iter(|| {
            generator.generate_multiple(black_box(&config)).unwrap()
        })
    });
}

fn bench_long_password(c: &mut Criterion) {
    let mut generator = PasswordGenerator::new();
    let mut config = PasswordConfig::default();
    config.length = 128;
    
    c.bench_function("generate_128_char_password", |b| {
        b.iter(|| {
            generator.generate(black_box(&config)).unwrap()
        })
    });
}

fn bench_complex_requirements(c: &mut Criterion) {
    let mut generator = PasswordGenerator::new();
    let mut config = PasswordConfig::default();
    config.require_digit = true;
    config.require_uppercase = true;
    config.require_symbol = true;
    config.exclude_ambiguous = true;
    
    c.bench_function("generate_complex_requirements", |b| {
        b.iter(|| {
            generator.generate(black_box(&config)).unwrap()
        })
    });
}

criterion_group!(
    benches, 
    bench_single_password,
    bench_multiple_passwords,
    bench_long_password,
    bench_complex_requirements
);
criterion_main!(benches);