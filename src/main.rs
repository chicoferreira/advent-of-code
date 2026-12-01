mod adventofcode;
mod solutions;

use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use solutions::all_solutions;

/// Advent of Code solutions.
#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run solutions on the puzzle input (examples are checked with `cargo test`)
    Run {
        /// Year to run (all years if omitted)
        year: Option<u16>,
        /// Day to run (all days if omitted)
        day: Option<u8>,
        /// Part to run (both parts if omitted)
        part: Option<u8>,
    },
    /// Download the puzzle input to `src/solutions/yearYYYY/data/inputs/DD.txt`
    Download { year: u16, day: u8 },
    /// Run a part on the puzzle input and submit the answer
    Submit { year: u16, day: u8, part: u8 },
}

fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    match Args::parse().command {
        Command::Run { year, day, part } => {
            let solutions = all_solutions()
                .filter(|s| year.is_none_or(|y| y == s.year))
                .filter(|s| day.is_none_or(|d| d == s.day))
                .filter(|s| part.is_none_or(|p| p == s.part))
                .map(|s| (s.year, s.day, s.part, s.func));

            for (year, day, part, func) in solutions {
                let input = input(year, day)?;
                let start = Instant::now();
                let answer = func(&input);
                let elapsed = start.elapsed();
                println!("{year} day {day:02} part {part}: {answer} ({elapsed:.2?})");
            }
        }
        Command::Download { year, day } => {
            let input = adventofcode::download_input(year, day)?;
            let path = input_path(year, day);
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::write(&path, input)
                .with_context(|| format!("failed to write {}", path.display()))?;
            println!("saved {}", path.display());
        }
        Command::Submit { year, day, part } => {
            let solution = all_solutions()
                .find(|s| s.year == year && s.day == day && s.part == part)
                .with_context(|| format!("no solution for {year} day {day} part {part}"))?;
            let answer = (solution.func)(&input(year, day)?);
            println!("submitting {answer}...");
            println!("{}", adventofcode::submit_answer(year, day, part, answer)?);
        }
    }
    Ok(())
}

fn input_path(year: u16, day: u8) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("src/solutions/year{year}/data/inputs/{day:02}.txt"))
}

fn input(year: u16, day: u8) -> Result<String> {
    let path = input_path(year, day);
    fs::read_to_string(&path).with_context(|| {
        format!(
            "missing {}, run `download {year} {day}` first",
            path.display()
        )
    })
}
