use super::Solution;

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;

#[rustfmt::skip]
pub const SOLUTIONS: &[Solution] = &[
    Solution { year: 2026, day: 1, part: 1, func: day01::part1 },
    Solution { year: 2026, day: 1, part: 2, func: day01::part2 },
    Solution { year: 2026, day: 2, part: 1, func: day02::part1 },
    Solution { year: 2026, day: 2, part: 2, func: day02::part2 },
    Solution { year: 2026, day: 3, part: 1, func: day03::part1 },
    Solution { year: 2026, day: 3, part: 2, func: day03::part2 },
    Solution { year: 2026, day: 4, part: 1, func: day04::part1 },
    Solution { year: 2026, day: 4, part: 2, func: day04::part2 },
    Solution { year: 2026, day: 5, part: 1, func: day05::part1 },
    Solution { year: 2026, day: 5, part: 2, func: day05::part2 },
];
