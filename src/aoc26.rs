mod day01;

use crate::Year;

pub fn year() -> Year<12> {
    Year::with_days([&day01::Day1])
}
