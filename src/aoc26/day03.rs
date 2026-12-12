use std::collections::HashSet;

use crate::Day;
pub struct Forrest {
    set: HashSet<(i32, i32)>,
    array: Vec<(i32, i32)>,
}

impl Forrest {
    fn squares(&self, aligned: bool) -> u32 {
        let pairs = self
            .array
            .iter()
            .copied()
            .enumerate()
            .flat_map(|(i, a)| self.array[i + 1..].iter().copied().map(move |c| (a, c)))
            .filter(|((x1, y1), (x2, y2))| {
                let dx = x2 - x1;
                let dy = y2 - y1;

                if aligned && dx.abs() != dy.abs() {
                    return false;
                }

                if (dx - dy) % 2 != 0 {
                    return false;
                }

                let b = ((x1 + x2 - dy) / 2, (y1 + y2 + dx) / 2);
                let d = ((x1 + x2 + dy) / 2, (y1 + y2 - dx) / 2);

                //
                self.set.contains(&b) && self.set.contains(&d)
            })
            .count() as u32
            / 2;

        pairs
    }
}

pub struct Day3;

impl Day for Day3 {
    const DAY: usize = 3;

    type Parsed = Forrest;
    type Part1 = u32;
    type Part2 = u32;

    fn parse(source: &str) -> Self::Parsed {
        let set: HashSet<_> = source
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .filter(|&(_, c)| c == '#')
                    .map(move |(x, _)| (x as i32, y as i32))
            })
            .collect();

        let mut array: Vec<_> = set.iter().copied().collect();

        array.sort_unstable();

        Forrest { set, array }
    }

    fn part1(input: &Self::Parsed) -> Option<Self::Part1> {
        Some(input.squares(true))

        // input.max_siz
    }

    fn part2(input: &Self::Parsed) -> Option<Self::Part2> {
        Some(input.squares(false))

        // TODO
    }
}
