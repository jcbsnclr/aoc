mod day01;
mod day02;
mod day03;
mod day04;

use crate::Year;

pub fn year() -> Year<12> {
    Year::with_days([&day01::Day1, &day02::Day2, &day03::Day3, &day04::Day4])
}
