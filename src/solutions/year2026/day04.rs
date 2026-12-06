fn can_cover(line: &[u8], p: usize) -> bool {
    // Given a barcode `line` and a length of instructions `p`:
    // For every `i` in `0..p` we need to check that every char in `i`, `i+p`, `i+2p`, ...  are all equal ignoring '?'
    // The `step_by` does this operation of looping through every char, collecting them in `known`
    (0..p).all(|i| {
        let mut known = line[i..].iter().step_by(p).filter(|b| **b != b'?');
        known.next().is_none_or(|first| known.all(|b| b == first))
    })
}

fn instructions(line: &str) -> u64 {
    let line = line.as_bytes();
    let result = (1..line.len()).find(|&p| can_cover(line, p));
    result.unwrap_or(line.len()) as u64
}

pub fn part1(input: &str) -> u64 {
    input.lines().map(instructions).sum()
}

pub fn part2(input: &str) -> u64 {
    instructions(&input.lines().collect::<String>())
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    #[test]
    fn part1() {
        assert_eq!(super::instructions("rgbrgbrgbr"), 3);
        assert_eq!(super::instructions("?rv"), 2);
        assert_eq!(super::instructions("o??v???y"), 5);
        assert_eq!(super::instructions("??bg?v??"), 4);
        assert_eq!(super::instructions("??b?????"), 1);
        assert_eq!(super::instructions("???"), 1);
        assert_eq!(super::part1("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???"), 16);
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"), 16)
    }
}
