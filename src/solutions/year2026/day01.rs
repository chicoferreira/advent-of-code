use itertools::Itertools;

pub fn solve(input: &str, most_common: bool) -> u64 {
    let mut occurrences = [0u16; 1000];

    let mut number = 0;
    for &b in input.as_bytes() {
        if b == b'\n' {
            occurrences[number] += 1;
            number = 0;
        } else {
            number = number * 10 + (b - b'0') as usize;
        }
    }

    occurrences
        .into_iter()
        .enumerate()
        .filter(|(_index, count)| *count != 0)
        .k_largest_by(3, |(_, a), (_, b)| {
            let ord = a.cmp(&b);
            if most_common { ord } else { ord.reverse() }
        })
        .map(|(index, _count)| index as u64)
        .product()
}

pub fn part1(input: &str) -> u64 {
    solve(input, true)
}

pub fn part2(input: &str) -> u64 {
    solve(input, false)
}

#[cfg(test)]
mod tests {
    const EXAMPLE: &str = include_str!("data/examples/01.txt");

    #[test]
    fn part1() {
        assert_eq!(super::part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2(EXAMPLE), 193050);
    }
}
