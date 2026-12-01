use std::collections::HashMap;

use crate::Day;

pub struct Day1;

#[derive(Clone, Copy)]
enum FrequencyOrder {
    MostCommon,
    LeastCommon,
}

impl Day1 {
    /// Product of the three IDs with the highest or lowest occurrence counts.
    fn top_thing_product(ids: &[u32], order: FrequencyOrder) -> u32 {
        let mut counters = HashMap::new();

        for &id in ids {
            *counters.entry(id).or_insert(0_u32) += 1;
        }

        let mut sorted: Vec<_> = counters.into_iter().collect();

        match order {
            FrequencyOrder::MostCommon => {
                sorted.sort_by(|(_, lhs), (_, rhs)| rhs.cmp(lhs));
            }
            FrequencyOrder::LeastCommon => {
                sorted.sort_by(|(_, lhs), (_, rhs)| lhs.cmp(rhs));
            }
        }

        sorted.into_iter().take(3).map(|(id, _)| id).product()
    }
}

impl Day for Day1 {
    const DAY: usize = 1;

    type Parsed = Box<[u32]>;
    type Part1 = u32;
    type Part2 = u32;

    fn parse(source: &str) -> Self::Parsed {
        source
            .lines()
            .map(|line| line.parse::<u32>().unwrap())
            .collect()
    }

    fn part1(input: &Self::Parsed) -> Option<Self::Part1> {
        Some(Self::top_thing_product(input, FrequencyOrder::MostCommon))
    }

    fn part2(input: &Self::Parsed) -> Option<Self::Part2> {
        Some(Self::top_thing_product(input, FrequencyOrder::LeastCommon))
    }
}
