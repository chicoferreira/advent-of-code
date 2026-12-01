use super::Solution;

pub mod day01;

#[rustfmt::skip]
pub const SOLUTIONS: &[Solution] = &[
    Solution { year: 2026, day: 1, part: 1, func: day01::part1 },
    Solution { year: 2026, day: 1, part: 2, func: day01::part2 },
];
