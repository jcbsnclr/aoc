use crate::Day;

pub struct Day2;

impl Day for Day2 {
    const DAY: usize = 2;

    type Parsed = Vec<char>;
    type Part1 = u64;
    type Part2 = u64;

    fn parse(source: &str) -> Self::Parsed {
        source.trim().chars().collect()
    }

    fn part1(input: &Self::Parsed) -> Option<Self::Part1> {
        let mut pat = "roygbv".chars().cycle().enumerate().peekable();

        for &c in input {
            pat.next();
            while let Some(_) = pat.next_if(|&(_, s)| s != c) {}
        }

        Some(pat.next().map(|(i, _)| i as u64).unwrap())
    }

    fn part2(input: &Self::Parsed) -> Option<Self::Part2> {
        let mut list = input.clone();

        let order = ['r', 'v', 'b', 'g', 'y', 'o'];

        list.sort_by(|&lhs, &rhs| {
            order
                .iter()
                .position(|&v| v == lhs)
                .unwrap()
                .cmp(&order.iter().position(|&v| v == rhs).unwrap())
        });

        let mut pat = "roygbv".chars().cycle().enumerate().peekable();

        for c in list {
            pat.next();
            while let Some(_) = pat.next_if(|&(_, s)| s != c) {}
        }

        Some(pat.next().map(|(i, _)| i as u64).unwrap())
    }
}
