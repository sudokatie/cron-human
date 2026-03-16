//! Benchmarks for cron-human parsing and generation
//!
//! Run with: cargo bench

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use chrono::Utc;

use cron_human::cron::parser::parse_cron;
use cron_human::cron::iterator::{next_run, next_runs};
use cron_human::natural::parser::parse_natural;
use cron_human::natural::converter::to_cron;
use cron_human::english::generator::to_english;

fn bench_cron_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("cron_parsing");
    
    let expressions = vec![
        ("simple", "* * * * *"),
        ("specific", "0 9 * * *"),
        ("range", "0 9-17 * * 1-5"),
        ("step", "*/15 * * * *"),
        ("list", "0 9,12,18 * * 1,3,5"),
        ("complex", "*/15 9-17 1-15 1,4,7,10 1-5"),
    ];
    
    for (name, expr) in expressions {
        group.bench_with_input(BenchmarkId::new("parse", name), expr, |b, expr| {
            b.iter(|| parse_cron(black_box(expr)))
        });
    }
    
    group.finish();
}

fn bench_natural_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("natural_parsing");
    
    let phrases = vec![
        ("simple", "every minute"),
        ("hourly", "every hour"),
        ("daily_time", "every day at 9am"),
        ("weekday", "every weekday at 9am"),
        ("interval", "every 15 minutes"),
        ("business", "every 15 minutes during business hours on weekdays"),
    ];
    
    for (name, phrase) in phrases {
        group.bench_with_input(BenchmarkId::new("parse", name), phrase, |b, phrase| {
            b.iter(|| parse_natural(black_box(phrase)))
        });
    }
    
    group.finish();
}

fn bench_natural_to_cron(c: &mut Criterion) {
    let mut group = c.benchmark_group("natural_to_cron");
    
    // Pre-parse schedules for conversion benchmark
    let phrases = vec![
        "every minute",
        "every day at 9am",
        "every weekday at 9am",
        "every 15 minutes during business hours",
    ];
    
    for phrase in phrases {
        if let Ok(schedule) = parse_natural(phrase) {
            group.bench_with_input(BenchmarkId::new("convert", phrase), &schedule, |b, schedule| {
                b.iter(|| to_cron(black_box(schedule)))
            });
        }
    }
    
    group.finish();
}

fn bench_english_generation(c: &mut Criterion) {
    let mut group = c.benchmark_group("english_generation");
    
    let expressions = vec![
        ("simple", "* * * * *"),
        ("daily", "0 9 * * *"),
        ("weekday", "0 9 * * 1-5"),
        ("complex", "*/15 9-17 * * 1-5"),
    ];
    
    for (name, cron) in expressions {
        if let Ok(expr) = parse_cron(cron) {
            group.bench_with_input(BenchmarkId::new("generate", name), &expr, |b, expr| {
                b.iter(|| to_english(black_box(expr), false))
            });
        }
    }
    
    group.finish();
}

fn bench_next_run(c: &mut Criterion) {
    let mut group = c.benchmark_group("next_run");
    
    let now = Utc::now();
    let expressions = vec![
        ("every_minute", "* * * * *"),
        ("daily", "0 9 * * *"),
        ("weekday", "0 9 * * 1-5"),
        ("monthly", "0 9 1 * *"),
    ];
    
    for (name, cron) in expressions {
        if let Ok(expr) = parse_cron(cron) {
            group.bench_with_input(BenchmarkId::new("single", name), &expr, |b, expr| {
                b.iter(|| next_run(black_box(expr), now))
            });
        }
    }
    
    group.finish();
}

fn bench_next_runs_batch(c: &mut Criterion) {
    let mut group = c.benchmark_group("next_runs_batch");
    
    let now = Utc::now();
    let expr = parse_cron("0 9 * * *").unwrap();
    
    for count in [10, 50, 100] {
        group.bench_with_input(BenchmarkId::new("count", count), &count, |b, &count| {
            b.iter(|| next_runs(black_box(&expr), count, now))
        });
    }
    
    group.finish();
}

criterion_group!(
    benches,
    bench_cron_parsing,
    bench_natural_parsing,
    bench_natural_to_cron,
    bench_english_generation,
    bench_next_run,
    bench_next_runs_batch,
);

criterion_main!(benches);
