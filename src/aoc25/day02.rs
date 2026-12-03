use crate::Day;

pub struct Day2;

impl Day for Day2 {
    const DAY: usize = 2;

    type Parsed = Box<[(u64, u64)]>;
    type Part1 = u64;
    type Part2 = u64;

    fn parse(source: &str) -> Self::Parsed {
        log::info!("{source}");

        source
            .trim()
            .split(',')
            .map(|r| {
                let mut split = r
                    .trim()
                    .splitn(2, '-')
                    .map(str::parse::<u64>)
                    .filter_map(Result::ok);

                // dbg!(&split);

                let lhs = split.next().unwrap();
                let rhs = split.next().unwrap();

                (lhs, rhs)
            })
            .collect()
    }

    fn part1(input: &Self::Parsed) -> Option<Self::Part1> {
        Some(
            input
                .iter()
                .flat_map(|&(lhs, rhs)| lhs..=rhs)
                .map(|id| (id.checked_ilog10().unwrap() + 1, id))
                .filter(|(len, _)| len % 2 == 0)
                .filter_map(|(len, id)| {
                    let top = id / (10_u64.pow(len / 2));
                    let bottom = id % 10_u64.pow(len / 2);

                    Some(id).filter(|_| top == bottom)
                })
                .sum(),
        )
    }

    fn part2(_input: &Self::Parsed) -> Option<Self::Part2> {
        // TODO
        None
    }
}
