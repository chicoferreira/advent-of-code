fn steps(from: u64, to: u64) -> u64 {
    (to + 5 - from) % 6 + 1
}

pub fn part1(input: &str) -> u64 {
    let mut position = 0;
    let mut color = 0; // starting color is red

    for byte in input.bytes() {
        let next = match byte {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => continue,
        };

        position += steps(color, next);
        color = next;
    }

    position
}

pub fn part2(input: &str) -> u64 {
    let mut counts = [0u64; 256];
    for b in input.bytes() {
        counts[b as usize] += 1;
    }

    let mut position = 0;
    let mut color = 0; // starting color is red

    for (next, letter) in [
        (0, b'r'),
        (5, b'v'),
        (4, b'b'),
        (3, b'g'),
        (2, b'y'),
        (1, b'o'),
    ] {
        let count = counts[letter as usize];

        if count > 0 {
            // sum the transition between the last color and the new one
            position += steps(color, next);
            color = next;
            // sum the rest of the colors, which is always 6 for each one
            position += (count - 1) * 6;
        }
    }

    position
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        assert_eq!(super::part1("obbvb"), 16);
        assert_eq!(super::part1("roygbv"), 11);
        assert_eq!(super::part1("vbgyor"), 30);
        assert_eq!(super::part1("vvvvvv"), 35);
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2("rybryb"), 32);
        assert_eq!(super::part2("vrvbvg"), 33);
        assert_eq!(super::part2("groovyyoyo"), 55);
        assert_eq!(super::part2("roygbvroygbvroygbv"), 103);
    }
}
