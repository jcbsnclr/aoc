//! # `aoc` -- Advent of Code solutions & framework written in Rust
//!
//! *NOTE:* AI has been used to generate boilerplate and some tangential features,
//!      refactoring etc. but design & implementation of days was by hand

mod aoc25;
mod aoc26;
mod cli;
mod error;

use std::fmt::Display;
use std::hint::black_box;
use std::io;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use clap::Parser;

use error::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solution {
    pub part1: Option<Box<str>>,
    pub part2: Option<Box<str>>,
}

pub trait Day {
    const DAY: usize;

    type Parsed;

    type Part1: Display;
    type Part2: Display;

    fn parse(source: &str) -> Self::Parsed;
    fn part1(input: &Self::Parsed) -> Option<Self::Part1>;
    fn part2(input: &Self::Parsed) -> Option<Self::Part2>;
}

#[derive(Debug, Clone, Copy)]
pub struct BenchResult {
    pub iterations: u64,
    pub elapsed: Duration,
}

impl BenchResult {
    pub fn per_iter(self) -> Duration {
        if self.iterations == 0 {
            Duration::ZERO
        } else {
            self.elapsed / self.iterations as u32
        }
    }
}

fn bench_loop(budget: Duration, mut f: impl FnMut()) -> BenchResult {
    f(); // warmup

    let start = Instant::now();
    let mut iterations = 0u64;

    loop {
        f();
        iterations += 1;
        if start.elapsed() >= budget {
            break;
        }
    }

    BenchResult {
        iterations,
        elapsed: start.elapsed(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parts {
    Part1,
    Part2,
    Both,
}

impl Parts {
    fn includes_part1(self) -> bool {
        matches!(self, Self::Part1 | Self::Both)
    }

    fn includes_part2(self) -> bool {
        matches!(self, Self::Part2 | Self::Both)
    }
}

pub trait DynDay {
    fn day(&self) -> usize;
    fn run(&self, input: &str, parts: Parts) -> Solution;

    fn bench_parse(&self, input: &str, budget: Duration) -> BenchResult;
    fn bench_part1(&self, input: &str, budget: Duration) -> Option<BenchResult>;
    fn bench_part2(&self, input: &str, budget: Duration) -> Option<BenchResult>;
    fn bench_total(&self, input: &str, budget: Duration) -> Option<BenchResult>;
}

impl<T> DynDay for T
where
    T: Day,
{
    fn day(&self) -> usize {
        T::DAY
    }

    fn run(&self, input: &str, parts: Parts) -> Solution {
        let parsed = T::parse(input);

        let part1 = if parts.includes_part1() {
            T::part1(&parsed).map(|value| value.to_string().into())
        } else {
            None
        };

        let part2 = if parts.includes_part2() {
            T::part2(&parsed).map(|value| value.to_string().into())
        } else {
            None
        };

        Solution { part1, part2 }
    }

    // Benchmarking is split into phases so parsing and each part can be
    // measured independently, with a final parse-and-solve measurement.
    fn bench_parse(&self, input: &str, budget: Duration) -> BenchResult {
        bench_loop(budget, || {
            black_box(T::parse(black_box(input)));
        })
    }

    fn bench_part1(&self, input: &str, budget: Duration) -> Option<BenchResult> {
        let parsed = T::parse(input);
        T::part1(&parsed)?;

        Some(bench_loop(budget, || {
            black_box(T::part1(black_box(&parsed)));
        }))
    }

    fn bench_part2(&self, input: &str, budget: Duration) -> Option<BenchResult> {
        let parsed = T::parse(input);
        T::part2(&parsed)?;

        Some(bench_loop(budget, || {
            black_box(T::part2(black_box(&parsed)));
        }))
    }

    fn bench_total(&self, input: &str, budget: Duration) -> Option<BenchResult> {
        let parsed = T::parse(input);
        T::part1(&parsed)?;
        T::part2(&parsed)?;

        Some(bench_loop(budget, || {
            let parsed = T::parse(black_box(input));
            black_box(T::part1(black_box(&parsed)));
            black_box(T::part2(black_box(&parsed)));
        }))
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct CheckSummary {
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
}

#[derive(Debug, Default)]
struct Expected {
    part1: Option<String>,
    part2: Option<String>,
}

fn parse_expected(source: &str) -> Result<Expected, String> {
    let mut expected = Expected::default();

    for (index, line) in source.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let (key, value) = line.split_once('=').ok_or_else(|| {
            format!(
                "line {}: expected `part1 = ...` or `part2 = ...`",
                index + 1
            )
        })?;

        let key = key.trim();
        let value = value.trim();
        if value.is_empty() {
            return Err(format!("line {}: empty value for {key}", index + 1));
        }

        let slot = match key {
            "part1" => &mut expected.part1,
            "part2" => &mut expected.part2,
            other => return Err(format!("line {}: unknown key {other:?}", index + 1)),
        };

        if slot.replace(value.to_owned()).is_some() {
            return Err(format!("line {}: duplicate {key}", index + 1));
        }
    }

    if expected.part1.is_none() && expected.part2.is_none() {
        return Err("expected file must define part1, part2, or both".to_owned());
    }

    Ok(expected)
}

fn compare_part(part: &str, actual: Option<&str>, expected: &str, failures: &mut Vec<String>) {
    match actual {
        Some(actual) if actual == expected => {}
        Some(actual) => failures.push(format!("{part}: expected {expected:?}, got {actual:?}")),
        None => failures.push(format!("{part}: expected {expected:?}, got None")),
    }
}

fn format_duration(duration: Duration) -> String {
    let nanos = duration.as_nanos();

    if nanos < 1_000 {
        format!("{nanos} ns")
    } else if nanos < 1_000_000 {
        format!("{:.2} µs", nanos as f64 / 1_000.0)
    } else if nanos < 1_000_000_000 {
        format!("{:.2} ms", nanos as f64 / 1_000_000.0)
    } else {
        format!("{:.2} s", nanos as f64 / 1_000_000_000.0)
    }
}

fn print_bench(day: usize, phase: &str, result: Option<BenchResult>) {
    match result {
        Some(result) => println!(
            "day {day:02} {phase:<5} {:>10}/iter ({} {} / {})",
            format_duration(result.per_iter()),
            result.iterations,
            if result.iterations == 1 {
                "iter"
            } else {
                "iters"
            },
            format_duration(result.elapsed),
        ),
        None => println!("day {day:02} {phase:<5} {:>10}", "-"),
    }
}

pub struct Year<const LEN: usize> {
    days: [Option<&'static dyn DynDay>; LEN],
}

impl<const LEN: usize> Year<LEN> {
    pub fn with_days<const N: usize>(days: [&'static dyn DynDay; N]) -> Year<LEN> {
        let mut year = Year { days: [None; LEN] };

        for day in days {
            year.days[day.day() - 1] = Some(day);
        }

        year
    }

    pub const fn len(&self) -> usize {
        LEN
    }

    fn get(&self, day: usize) -> Result<Option<&'static dyn DynDay>, Error> {
        let index = day
            .checked_sub(1)
            .filter(|&index| index < LEN)
            .ok_or(Error::DayOutOfRange { day, len: LEN })?;

        Ok(self.days[index])
    }

    fn read_case(input_dir: &Path, day: usize, case: &str) -> Result<String, Error> {
        let stem = case.strip_suffix(".txt").unwrap_or(case);
        let path = input_dir
            .join(format!("{day:02}"))
            .join(format!("{stem}.txt"));

        match std::fs::read_to_string(&path) {
            Ok(source) => Ok(source),
            Err(source) => Err(Error::ReadInput { path, source }),
        }
    }

    pub fn run(
        &self,
        input_dir: &Path,
        days: RangeInclusive<usize>,
        cases: &[&str],
    ) -> Result<(), Error> {
        for day in days {
            let Some(day_impl) = self.get(day)? else {
                println!("day {day:02}: not implemented");
                continue;
            };

            for &case in cases {
                let source = Self::read_case(input_dir, day, case)?;
                let solution = day_impl.run(&source, Parts::Both);
                let label = if case == "input" {
                    String::new()
                } else {
                    format!(" {case}")
                };

                println!(
                    "day {day:02}{label}: part1={} part2={}",
                    solution.part1.as_deref().unwrap_or("-"),
                    solution.part2.as_deref().unwrap_or("-"),
                );
            }
        }

        Ok(())
    }

    // Testing runner: vibe-coded from a manually designed format. Every
    // NN/*.txt file is a case; its NN/*.exp file declares the expected parts
    // with `part1 = ...` and/or `part2 = ...`. Only declared parts are run.
    pub fn check(
        &self,
        input_dir: &Path,
        days: RangeInclusive<usize>,
        cases: &[&str],
    ) -> Result<CheckSummary, Error> {
        let mut summary = CheckSummary::default();

        for day in days {
            let Some(day_impl) = self.get(day)? else {
                println!("day {day:02}: not implemented, skipped");
                summary.skipped += 1;
                continue;
            };

            let dir = input_dir.join(format!("{day:02}"));

            let mut input_paths: Vec<PathBuf> = if cases.is_empty() {
                let entries = match std::fs::read_dir(&dir) {
                    Ok(entries) => entries,
                    Err(err) if err.kind() == io::ErrorKind::NotFound => {
                        println!("day {day:02}: no tests");
                        summary.skipped += 1;
                        continue;
                    }
                    Err(source) => return Err(Error::ReadDir { path: dir, source }),
                };

                entries
                    .filter_map(|entry| entry.ok())
                    .map(|entry| entry.path())
                    .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("txt"))
                    .collect()
            } else {
                cases
                    .iter()
                    .map(|case| {
                        let case = *case;
                        let stem = case.strip_suffix(".txt").unwrap_or(case);
                        dir.join(format!("{stem}.txt"))
                    })
                    .collect()
            };
            input_paths.sort();

            for input_path in input_paths {
                let name = input_path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or("<unknown>");
                let exp_path = input_path.with_extension("exp");

                if !input_path.is_file() {
                    println!("day {day:02} {name}: FAIL missing {}", input_path.display());
                    summary.failed += 1;
                    continue;
                }

                let expected = match std::fs::read_to_string(&exp_path) {
                    Ok(source) => match parse_expected(&source) {
                        Ok(expected) => expected,
                        Err(message) => {
                            println!(
                                "day {day:02} {name}: FAIL invalid {}: {message}",
                                exp_path.display()
                            );
                            summary.failed += 1;
                            continue;
                        }
                    },
                    Err(err) if err.kind() == io::ErrorKind::NotFound => {
                        println!("day {day:02} {name}: FAIL missing {}", exp_path.display());
                        summary.failed += 1;
                        continue;
                    }
                    Err(err) => {
                        println!(
                            "day {day:02} {name}: FAIL read {}: {err}",
                            exp_path.display()
                        );
                        summary.failed += 1;
                        continue;
                    }
                };

                let input = match std::fs::read_to_string(&input_path) {
                    Ok(input) => input,
                    Err(err) => {
                        println!(
                            "day {day:02} {name}: FAIL read {}: {err}",
                            input_path.display()
                        );
                        summary.failed += 1;
                        continue;
                    }
                };

                let parts = match (&expected.part1, &expected.part2) {
                    (Some(_), Some(_)) => Parts::Both,
                    (Some(_), None) => Parts::Part1,
                    (None, Some(_)) => Parts::Part2,
                    (None, None) => {
                        println!("day {day:02} {name}: FAIL no expected parts");
                        summary.failed += 1;
                        continue;
                    }
                };

                let solution = day_impl.run(&input, parts);
                let actual1 = solution.part1;
                let actual2 = solution.part2;

                let mut failures = Vec::new();

                if let Some(expected1) = expected.part1.as_deref() {
                    compare_part("part1", actual1.as_deref(), expected1, &mut failures);
                }
                if let Some(expected2) = expected.part2.as_deref() {
                    compare_part("part2", actual2.as_deref(), expected2, &mut failures);
                }

                if failures.is_empty() {
                    println!("day {day:02} {name}: ok");
                    summary.passed += 1;
                } else {
                    println!("day {day:02} {name}: FAIL");
                    for failure in failures {
                        println!("  {failure}");
                    }
                    summary.failed += 1;
                }
            }
        }

        Ok(summary)
    }

    // Benchmark harness: vibe-coded from a manually designed phase order.
    // Parsing is timed alone, then each part with parsing excluded, then the
    // whole parse-and-solve path.
    pub fn bench(
        &self,
        input_dir: &Path,
        days: RangeInclusive<usize>,
        cases: &[&str],
        budget: Duration,
    ) -> Result<(), Error> {
        let days: Vec<usize> = days.collect();

        println!("benchmark budget: {} per phase", format_duration(budget));

        for &case in cases {
            println!("benchmark case: {case}");

            for &day in &days {
                let Some(day_impl) = self.get(day)? else {
                    println!("day {day:02}: not implemented");
                    continue;
                };

                let input = Self::read_case(input_dir, day, case)?;

                print_bench(day, "parse", Some(day_impl.bench_parse(&input, budget)));
                print_bench(day, "part1", day_impl.bench_part1(&input, budget));
                print_bench(day, "part2", day_impl.bench_part2(&input, budget));
                print_bench(day, "total", day_impl.bench_total(&input, budget));
            }
        }

        Ok(())
    }
}

fn main() -> Result<(), Error> {
    env_logger::init();

    let cli = cli::Cli::parse();
    log::debug!("cli: {cli:?}");

    let year = match cli.year {
        2025 => aoc25::year(),
        2026 => aoc26::year(),
        year => return Err(Error::UnknownYear { year }),
    };

    let days = match cli.days {
        Some(days) => days,
        None => 1..=year.len(),
    };

    let selected_cases: Vec<&str> = cli
        .cases
        .iter()
        .map(|case| case.trim())
        .filter(|case| !case.is_empty())
        .collect();

    let run_cases: Vec<&str> = if selected_cases.is_empty() {
        vec!["input"]
    } else {
        selected_cases.clone()
    };

    if cli.test {
        let summary = year.check(&cli.input, days, &selected_cases)?;

        if summary.failed > 0 {
            return Err(Error::CheckFailed {
                passed: summary.passed,
                failed: summary.failed,
                skipped: summary.skipped,
            });
        }

        println!(
            "{} passed, {} failed, {} skipped",
            summary.passed, summary.failed, summary.skipped
        );
    } else if cli.bench {
        if cfg!(debug_assertions) {
            eprintln!("warning: benchmarks in debug mode; run with --release");
        }

        let budget = Duration::from_millis(cli.bench_ms);
        year.bench(&cli.input, days, &run_cases, budget)?;
    } else {
        year.run(&cli.input, days, &run_cases)?;
    }

    Ok(())
}
