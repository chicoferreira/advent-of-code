use super::Solution;

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

#[rustfmt::skip]
pub const SOLUTIONS: &[Solution] = &[
    Solution { year: 2025, day: 1, part: 1, func: day01::part1 },
    Solution { year: 2025, day: 1, part: 2, func: day01::part2 },
    Solution { year: 2025, day: 2, part: 1, func: day02::part1 },
    Solution { year: 2025, day: 2, part: 2, func: day02::part2 },
    Solution { year: 2025, day: 3, part: 1, func: day03::part1 },
    Solution { year: 2025, day: 3, part: 2, func: day03::part2 },
    Solution { year: 2025, day: 4, part: 1, func: day04::part1 },
    Solution { year: 2025, day: 4, part: 2, func: day04::part2 },
    Solution { year: 2025, day: 5, part: 1, func: day05::part1 },
    Solution { year: 2025, day: 5, part: 2, func: day05::part2 },
    Solution { year: 2025, day: 6, part: 1, func: day06::part1 },
    Solution { year: 2025, day: 6, part: 2, func: day06::part2 },
    Solution { year: 2025, day: 7, part: 1, func: day07::part1 },
    Solution { year: 2025, day: 7, part: 2, func: day07::part2 },
    Solution { year: 2025, day: 8, part: 1, func: day08::part1 },
    Solution { year: 2025, day: 8, part: 2, func: day08::part2 },
    Solution { year: 2025, day: 9, part: 1, func: day09::part1 },
    Solution { year: 2025, day: 9, part: 2, func: day09::part2 },
    Solution { year: 2025, day: 10, part: 1, func: day10::part1 },
    Solution { year: 2025, day: 10, part: 2, func: day10::part2 },
    Solution { year: 2025, day: 11, part: 1, func: day11::part1 },
    Solution { year: 2025, day: 11, part: 2, func: day11::part2 },
    Solution { year: 2025, day: 12, part: 1, func: day12::part1 },
];
