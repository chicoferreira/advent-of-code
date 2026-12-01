use std::{panic, str::FromStr};

#[derive(Copy, Clone)]
enum Operator {
    Add,
    Multiply,
}

impl FromStr for Operator {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "+" => Ok(Operator::Add),
            "*" => Ok(Operator::Multiply),
            _ => Err(format!("invalid operator: {}", s)),
        }
    }
}

pub fn part1(input: &str) -> u64 {
    let mut lines = input
        .lines()
        .map(|line| line.split_whitespace())
        .collect::<Vec<_>>();

    let Some((operators_line, numbers_lines)) = lines.split_last_mut() else {
        panic!("invalid input")
    };

    let mut result = 0;

    loop {
        let Some(operator) = operators_line.next() else {
            break;
        };

        let operator = operator.parse().unwrap();

        let mut line_result = match operator {
            Operator::Add => 0,
            Operator::Multiply => 1,
        };

        for line in &mut *numbers_lines {
            let number: u64 = line.next().unwrap().parse().unwrap();
            match operator {
                Operator::Add => line_result += number,
                Operator::Multiply => line_result *= number,
            }
        }
        result += line_result;
    }

    result
}

pub fn part2(input: &str) -> u64 {
    let mut lines = input.lines().map(str::chars).collect::<Vec<_>>();

    let Some((operators_line, numbers_lines)) = lines.split_last_mut() else {
        panic!("invalid input")
    };

    let mut result = 0;

    let mut current_problem = 0;
    let mut current_operator = Operator::Add;

    loop {
        let Some(operator) = operators_line.next() else {
            break;
        };

        match operator {
            '+' => {
                result += current_problem;
                current_operator = Operator::Add;
                current_problem = 0;
            }
            '*' => {
                result += current_problem;
                current_operator = Operator::Multiply;
                current_problem = 1;
            }
            ' ' => {}
            _ => panic!("invalid operator"),
        };

        let mut number = 0;

        for line in &mut *numbers_lines {
            let char = line.next().unwrap();
            if let Some(digit) = char.to_digit(10) {
                number = number * 10 + digit as u64;
            }
        }

        // check if number has changed (we are not in the last index of the column of this number)
        if number != 0 {
            match current_operator {
                Operator::Add => current_problem += number,
                Operator::Multiply => current_problem *= number,
            }
        }
    }

    result += current_problem;

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let result = part1(include_str!("data/examples/06.txt"));
        assert_eq!(result, 4277556);
    }

    #[test]
    fn test_part2() {
        let result = part2(include_str!("data/examples/06.txt"));
        assert_eq!(result, 3263827);
    }
}
