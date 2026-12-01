use crate::Day;

pub struct Day1;

impl Day for Day1 {
    const DAY: usize = 1;

    type Parsed = Box<[i64]>;
    type Part1 = u64;
    type Part2 = u64;

    fn parse(source: &str) -> Self::Parsed {
        source
            .lines()
            .map(|s| {
                let (lhs, rhs) = s.split_at(1);

                let sign = match lhs {
                    "L" => -1,
                    "R" => 1,
                    c => unreachable!("{c}"),
                };

                let scalar: i64 = rhs.parse().expect("bad integer");

                sign * scalar
            })
            .collect()
    }

    fn part1(input: &Self::Parsed) -> Option<Self::Part1> {
        let mut dial = 50;
        let mut count = 0;

        for val in input {
            dial = (dial + val).rem_euclid(100);

            if dial == 0 {
                count += 1;
            }
        }

        Some(count)
    }

    fn part2(_input: &Self::Parsed) -> Option<Self::Part2> {
        // TODO
        None
    }
}
