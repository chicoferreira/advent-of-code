//! Everything that talks to adventofcode.com. Needs the `AOC_SESSION` cookie.

use std::{env, sync::Arc};

use anyhow::{Context, Result};
use reqwest::{blocking::Client, cookie::Jar};
use scraper::{Html, Selector};
use serde::Serialize;

const URL: &str = "https://adventofcode.com";

pub fn download_input(year: u16, day: u8) -> Result<String> {
    let response = client()?
        .get(format!("{URL}/{year}/day/{day}/input"))
        .send()?
        .error_for_status()?;
    Ok(response.text()?)
}

/// The form AoC's answer page posts.
#[derive(Serialize)]
struct Answer {
    level: u8,
    answer: u64,
}

/// Submits `answer` and returns AoC's reply, e.g. "That's the right answer! ...".
pub fn submit_answer(year: u16, day: u8, part: u8, answer: u64) -> Result<String> {
    let html = client()?
        .post(format!("{URL}/{year}/day/{day}/answer"))
        .form(&Answer {
            level: part,
            answer,
        })
        .send()?
        .error_for_status()?
        .text()?;
    article_text(&html).context("no <article> in AoC's reply")
}

fn client() -> Result<Client> {
    let session = env::var("AOC_SESSION").context("AOC_SESSION not set")?;
    let jar = Jar::default();
    jar.add_cookie_str(&format!("session={session}"), &URL.parse()?);
    let client = Client::builder()
        .user_agent("advent-of-code-runner (reqwest)")
        .cookie_provider(Arc::new(jar))
        .build()?;
    Ok(client)
}

fn article_text(html: &str) -> Option<String> {
    let selector = Selector::parse("article").unwrap();
    let article = Html::parse_document(html)
        .select(&selector)
        .next()?
        .text()
        .collect::<String>();
    Some(article.trim().to_string())
}
