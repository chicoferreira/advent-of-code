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
pub mod day13;
pub mod day14;
pub mod day15;
pub mod day16;
pub mod day17;
pub mod day18;
pub mod day19;
pub mod day20;
pub mod day21;
pub mod day22;
pub mod day23;
pub mod day24;
pub mod day25;

#[rustfmt::skip]
pub const SOLUTIONS: &[Solution] = &[
    Solution { year: 2023, day: 1, part: 1, func: day01::part1 },
    Solution { year: 2023, day: 1, part: 2, func: day01::part2 },
    Solution { year: 2023, day: 2, part: 1, func: day02::part1 },
    Solution { year: 2023, day: 2, part: 2, func: day02::part2 },
    Solution { year: 2023, day: 3, part: 1, func: day03::part1 },
    Solution { year: 2023, day: 3, part: 2, func: day03::part2 },
    Solution { year: 2023, day: 4, part: 1, func: day04::part1 },
    Solution { year: 2023, day: 4, part: 2, func: day04::part2 },
    Solution { year: 2023, day: 5, part: 1, func: day05::part1 },
    Solution { year: 2023, day: 5, part: 2, func: day05::part2 },
    Solution { year: 2023, day: 6, part: 1, func: day06::part1 },
    Solution { year: 2023, day: 6, part: 2, func: day06::part2 },
    Solution { year: 2023, day: 7, part: 1, func: day07::part1 },
    Solution { year: 2023, day: 7, part: 2, func: day07::part2 },
    Solution { year: 2023, day: 8, part: 1, func: day08::part1 },
    Solution { year: 2023, day: 8, part: 2, func: day08::part2 },
    Solution { year: 2023, day: 9, part: 1, func: day09::part1 },
    Solution { year: 2023, day: 9, part: 2, func: day09::part2 },
    Solution { year: 2023, day: 10, part: 1, func: day10::part1 },
    Solution { year: 2023, day: 10, part: 2, func: day10::part2 },
    Solution { year: 2023, day: 11, part: 1, func: day11::part1 },
    Solution { year: 2023, day: 11, part: 2, func: day11::part2 },
    Solution { year: 2023, day: 12, part: 1, func: day12::part1 },
    Solution { year: 2023, day: 12, part: 2, func: day12::part2 },
    Solution { year: 2023, day: 13, part: 1, func: day13::part1 },
    Solution { year: 2023, day: 13, part: 2, func: day13::part2 },
    Solution { year: 2023, day: 14, part: 1, func: day14::part1 },
    Solution { year: 2023, day: 14, part: 2, func: day14::part2 },
    Solution { year: 2023, day: 15, part: 1, func: day15::part1 },
    Solution { year: 2023, day: 15, part: 2, func: day15::part2 },
    Solution { year: 2023, day: 16, part: 1, func: day16::part1 },
    Solution { year: 2023, day: 16, part: 2, func: day16::part2 },
    Solution { year: 2023, day: 17, part: 1, func: day17::part1 },
    Solution { year: 2023, day: 17, part: 2, func: day17::part2 },
    Solution { year: 2023, day: 18, part: 1, func: day18::part1 },
    Solution { year: 2023, day: 18, part: 2, func: day18::part2 },
    Solution { year: 2023, day: 19, part: 1, func: day19::part1 },
    Solution { year: 2023, day: 19, part: 2, func: day19::part2 },
    Solution { year: 2023, day: 20, part: 1, func: day20::part1 },
    Solution { year: 2023, day: 20, part: 2, func: day20::part2 },
    Solution { year: 2023, day: 21, part: 1, func: day21::part1 },
    Solution { year: 2023, day: 21, part: 2, func: day21::part2 },
    Solution { year: 2023, day: 22, part: 1, func: day22::part1 },
    Solution { year: 2023, day: 22, part: 2, func: day22::part2 },
    Solution { year: 2023, day: 23, part: 1, func: day23::part1 },
    Solution { year: 2023, day: 23, part: 2, func: day23::part2 },
    Solution { year: 2023, day: 24, part: 1, func: day24::part1 },
    Solution { year: 2023, day: 24, part: 2, func: day24::part2 },
    Solution { year: 2023, day: 25, part: 1, func: day25::part1 },
];
