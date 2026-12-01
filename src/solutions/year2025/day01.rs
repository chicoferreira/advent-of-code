pub fn part1(input: &str) -> u64 {
    let mut code = 50;
    let mut result = 0;
    for line in input.lines() {
        let number: i64 = line[1..].parse().unwrap();
        let number = match &line[..1] {
            "L" => -number,
            "R" => number,
            _ => panic!("Invalid direction"),
        };

        code = (code + number).rem_euclid(100);
        if code == 0 {
            result += 1;
        }
    }

    result
}

pub fn part2(input: &str) -> u64 {
    let mut code = 50;
    let mut result = 0;
    for line in input.lines() {
        let number: i64 = line[1..].parse().unwrap();
        let number = match &line[..1] {
            "L" => -number,
            "R" => number,
            _ => panic!("Invalid direction"),
        };

        let new_code = code + number;
        let revolutions = (new_code / 100).abs() as u64;

        let revolutions = if code != 0 && new_code <= 0 {
            revolutions + 1
        } else {
            revolutions
        };

        code = new_code.rem_euclid(100);
        result += revolutions;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let result = part1(include_str!("data/examples/01.txt"));
        assert_eq!(result, 3);
    }

    #[test]
    fn test_part2() {
        let result = part2(include_str!("data/examples/01.txt"));
        assert_eq!(result, 6);
    }
}
