pub fn part1(input: &str) -> u64 {
    let result: u32 = input
        .lines()
        .filter_map(|line| {
            let string: String = line.matches(char::is_numeric).collect();
            let x = string.chars().next()?.to_digit(10)?;
            let y = string.chars().last()?.to_digit(10)?;
            Some(x * 10 + y)
        })
        .sum::<u32>();
    result as u64
}

pub fn part2(input: &str) -> u64 {
    let mut mappings = vec![
        ("one".to_string(), 1),
        ("two".to_string(), 2),
        ("three".to_string(), 3),
        ("four".to_string(), 4),
        ("five".to_string(), 5),
        ("six".to_string(), 6),
        ("seven".to_string(), 7),
        ("eight".to_string(), 8),
        ("nine".to_string(), 9),
    ];

    for i in 1..=9 {
        mappings.push((format!("{i}"), i));
    }

    let mut result = 0;

    for line in input.lines() {
        let mut digits = Vec::new();

        for i in 0..line.len() {
            for (s, n) in &mappings {
                if line[i..].starts_with(s) {
                    digits.push(n);
                }
            }
        }

        result += *digits.first().unwrap() * 10 + *digits.last().unwrap();
    }

    result as u64
}

#[cfg(test)]
mod tests {
    #[test]
    fn part2() {
        assert_eq!(super::part2(include_str!("data/examples/01-2.txt")), 281);
    }
}
