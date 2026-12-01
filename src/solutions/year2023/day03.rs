use std::cmp::min;

struct Grid<'a> {
    matrix: Vec<&'a str>,
}

impl<'a> Grid<'a> {
    fn get(&self, x: usize, y: usize) -> Option<char> {
        self.matrix.get(y).and_then(|row| row.chars().nth(x))
    }

    fn vertical_length(&self) -> usize {
        self.matrix.len()
    }

    fn horizontal_length(&self) -> usize {
        self.matrix.get(0).map_or(0, |row| row.len())
    }

    fn is_symbol(&self, x: usize, y: usize) -> bool {
        self.get(x, y)
            .map(|c| !c.is_ascii_digit() && c != '.')
            .unwrap_or(false)
    }

    fn check_symbols_in_bounds(&self, line: usize, start_x: usize, end_x: usize) -> bool {
        fn sub_no_overflow(a: usize, b: usize) -> usize {
            if a > b { a - b } else { 0 }
        }

        let start_x = sub_no_overflow(start_x, 1);
        let start_y = sub_no_overflow(line, 1);

        let end_x = min(end_x + 1, self.horizontal_length());
        let end_y = min(line + 1, self.vertical_length());

        for y in start_y..=end_y {
            for x in start_x..=end_x {
                if self.is_symbol(x, y) {
                    return true;
                }
            }
        }
        return false;
    }
}

fn parse_input<'a>(input: &'a str) -> Grid<'a> {
    let matrix = input.lines().collect::<Vec<&'a str>>();

    Grid { matrix }
}

impl<'a> Grid<'a> {
    fn get_line(&self, line: usize) -> Option<&'a str> {
        self.matrix.get(line).map(|s| *s)
    }

    fn get_numbers_around(&self, x: usize, y: usize, num_regex: &regex::Regex) -> Vec<u32> {
        fn sub_no_overflow(a: usize, b: usize) -> usize {
            if a > b { a - b } else { 0 }
        }

        [self.get_line(y - 1), self.get_line(y), self.get_line(y + 1)]
            .iter()
            .filter_map(|option| *option)
            .flat_map(|line| {
                num_regex
                    .find_iter(line)
                    .filter(|m| {
                        let start = m.start();
                        let end = m.end() - 1;

                        (sub_no_overflow(start, 1) <= x && x <= end) || (start <= x && end + 1 >= x)
                    })
                    .map(|m| m.as_str())
                    .collect::<Vec<&str>>()
            })
            .filter_map(|n: &str| n.parse::<u32>().ok())
            .collect()
    }
}

pub fn part1(input: &str) -> u64 {
    let grid = parse_input(input);
    let num_pattern = regex::Regex::new(r"\d+").unwrap();

    let mut part1 = 0;
    for (line_i, &line) in grid.matrix.iter().enumerate() {
        for m in num_pattern.find_iter(line) {
            if grid.check_symbols_in_bounds(line_i, m.start(), m.end() - 1) {
                part1 += m.as_str().parse::<usize>().unwrap_or(0);
            }
        }
    }
    part1 as u64
}

pub fn part2(input: &str) -> u64 {
    let grid = parse_input(input);
    let num_regex = regex::Regex::new(r"\d+").unwrap();

    let part2: u32 = grid
        .matrix
        .iter()
        .enumerate()
        .flat_map(|(y, &line)| {
            line.match_indices('*')
                .map(|(x, _)| grid.get_numbers_around(x, y, &num_regex))
                .filter(|numbers| numbers.len() == 2)
                .map(|numbers| numbers.iter().product::<u32>())
                .collect::<Vec<u32>>()
        })
        .sum();
    part2 as u64
}

#[cfg(test)]
mod tests {
    const EXAMPLE: &str = include_str!("data/examples/03.txt");

    #[test]
    fn part1() {
        assert_eq!(super::part1(EXAMPLE), 4361);
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(EXAMPLE), 467835);
    }
}
