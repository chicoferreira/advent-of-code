mod adventofcode;
mod solutions;

use std::{
    fs,
    hint::black_box,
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
    /// Time solutions over many runs on the puzzle input (use with `--release`)
    Bench {
        /// Year to bench (all years if omitted)
        year: Option<u16>,
        /// Day to bench (all days if omitted)
        day: Option<u8>,
        /// Part to bench (both parts if omitted)
        part: Option<u8>,
        /// Number of timed runs per solution
        #[arg(long, default_value_t = 1000)]
        iters: u32,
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
            for s in matching(year, day, part) {
                let input = input(s.year, s.day)?;
                let start = Instant::now();
                let answer = (s.func)(&input);
                let elapsed = start.elapsed();
                println!(
                    "{} day {:02} part {}: {answer} ({elapsed:.2?})",
                    s.year, s.day, s.part
                );
            }
        }
        Command::Bench {
            year,
            day,
            part,
            iters,
        } => {
            anyhow::ensure!(iters > 0, "--iters must be at least 1");
            for s in matching(year, day, part) {
                let input = input(s.year, s.day)?;
                // Warm-up so caches and branch predictors don't skew the first timed runs.
                for _ in 0..iters / 10 {
                    black_box((s.func)(black_box(&input)));
                }

                let mut times: Vec<_> = (0..iters)
                    .map(|_| {
                        let start = Instant::now();
                        black_box((s.func)(black_box(&input)));
                        start.elapsed()
                    })
                    .collect();

                times.sort();

                let answer = (s.func)(&input);

                let min = times[0];
                let median = times[times.len() / 2];

                println!(
                    "{} day {:02} part {}: {answer} (min {min:.2?}, median {median:.2?}, {iters} runs)",
                    s.year, s.day, s.part,
                );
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

fn matching(
    year: Option<u16>,
    day: Option<u8>,
    part: Option<u8>,
) -> impl Iterator<Item = &'static solutions::Solution> {
    all_solutions()
        .filter(move |s| year.is_none_or(|y| y == s.year))
        .filter(move |s| day.is_none_or(|d| d == s.day))
        .filter(move |s| part.is_none_or(|p| p == s.part))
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
