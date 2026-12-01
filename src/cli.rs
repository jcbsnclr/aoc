use std::ops::RangeInclusive;
use std::path::PathBuf;

use clap::Parser;

// NOTE: This CLI parser was vibe-coded from a manually designed interface.
// It is intentionally small, but review the flag semantics before relying on it.

#[derive(Debug, Parser)]
#[command(name = "aoc", version, about = "Advent of Code runner")]
pub struct Cli {
    /// Puzzle year (e.g. 2025)
    pub year: u16,

    /// Day or inclusive range (e.g. 1 or 1-5)
    #[arg(value_parser = parse_days)]
    pub days: Option<RangeInclusive<usize>>,

    /// Year input directory (e.g. input/25)
    #[arg(short = 'i', long = "input", env = "AOC_INPUT", value_name = "DIR")]
    pub input: PathBuf,

    /// Comma-separated case names within each day directory (default: input; with --test, empty means all)
    #[arg(short = 'c', long = "case", value_name = "NAME", value_delimiter = ',')]
    pub cases: Vec<String>,

    /// Run test cases from the input directory
    #[arg(short, long, alias = "check", conflicts_with = "bench")]
    pub test: bool,

    /// Benchmark parsing, part 1, part 2, and the total
    #[arg(short, long, conflicts_with = "test")]
    pub bench: bool,

    /// Benchmark budget per phase, in milliseconds
    #[arg(
        short = 'm',
        long,
        value_name = "MS",
        default_value_t = 200,
        requires = "bench"
    )]
    pub bench_ms: u64,
}

fn parse_days(s: &str) -> Result<RangeInclusive<usize>, String> {
    let (start, end) = match s.split_once('-') {
        Some((start, end)) => (
            start
                .parse::<usize>()
                .map_err(|_| format!("invalid day: {start}"))?,
            end.parse::<usize>()
                .map_err(|_| format!("invalid day: {end}"))?,
        ),
        None => {
            let day = s
                .parse::<usize>()
                .map_err(|_| format!("invalid day: {s}"))?;
            (day, day)
        }
    };

    if start == 0 {
        return Err("days are 1-based".to_string());
    }
    if end < start {
        return Err(format!("invalid range: {start}-{end}"));
    }

    Ok(start..=end)
}
