pub mod year2023;
pub mod year2024;
pub mod year2025;
pub mod year2026;

pub struct Solution {
    pub year: u16,
    pub day: u8,
    pub part: u8,
    pub func: fn(&str) -> u64,
}

/// Every solution of every year.
pub fn all_solutions() -> impl Iterator<Item = &'static Solution> {
    [
        year2023::SOLUTIONS,
        year2024::SOLUTIONS,
        year2025::SOLUTIONS,
        year2026::SOLUTIONS,
    ]
    .into_iter()
    .flatten()
}
