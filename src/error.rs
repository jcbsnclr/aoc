use std::io;
use std::path::PathBuf;

use thiserror::Error;

#[derive(Error)]
pub enum Error {
    #[error("unknown year {year}")]
    UnknownYear { year: u16 },

    #[error("day {day} is out of range (1..={len})")]
    DayOutOfRange { day: usize, len: usize },

    #[error("failed to read input file {}: {source}", .path.display())]
    ReadInput {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("failed to read directory {}: {source}", .path.display())]
    ReadDir {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    #[error("{failed} check(s) failed ({passed} passed, {skipped} skipped)")]
    CheckFailed {
        passed: usize,
        failed: usize,
        skipped: usize,
    },
}

// `main` returns `Result<(), Error>`, and Rust prints the `Debug` form on
// failure. Delegate to `Display` so users see the thiserror message instead of
// the enum's structural representation.
impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}
