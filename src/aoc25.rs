mod day01;
mod day02;

use crate::Year;

pub fn year() -> Year<12> {
    Year::with_days([&day01::Day1, &day02::Day2])
}
