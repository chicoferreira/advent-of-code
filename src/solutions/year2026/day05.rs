enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Button {
    fn parse(input: &str) -> Self {
        let input = input.as_bytes();
        let num = |i| (i - b'0') as u64;

        match input[1] {
            d if d.is_ascii_digit() => match input[2] {
                b'-' => Button::Replace(num(input[1]), num(input[4])),
                b']' => Button::Append(num(input[1])),
                _ => panic!("Invalid input"),
            },
            b'*' => Button::Multiply(num(input[2])),
            b'/' => Button::Divide(num(input[2])),
            b'o' => Button::Octal,
            b'b' => Button::Backspace,
            _ => panic!("Invalid input"),
        }
    }

    fn apply(&self, n: u64) -> u64 {
        match *self {
            Button::Append(i) => n * 10 + i,
            Button::Multiply(i) => n * i,
            Button::Divide(i) => n / i,
            Button::Replace(a, b) => map_digits(n, 10, |d| if d == a { b } else { d }),
            Button::Octal => map_digits(n, 8, |d| d),
            Button::Backspace => n / 10,
        }
    }
}

fn map_digits(mut n: u64, base: u64, f: impl Fn(u64) -> u64) -> u64 {
    let (mut out, mut place) = (0, 1);
    loop {
        out += f(n % base) * place;
        n /= base;
        if n == 0 {
            return out;
        }
        place *= 10;
    }
}

fn reachable_sum(input: &str, max_presses: usize) -> u64 {
    const LIMIT: u64 = 10000; // For part 1 no value gets close to 10000 and for part 2 there is a limit on 4 digit numbers

    let buttons: Vec<_> = input.split_whitespace().map(Button::parse).collect();
    let mut seen = [false; LIMIT as usize];
    seen[0] = true;
    let mut frontier = vec![0];

    // equivalent to hashset.insert(): inserts and returns true if the value was not present
    let mut insert = |n| !std::mem::replace(&mut seen[n as usize], true);

    for _ in 0..max_presses {
        if frontier.is_empty() {
            break;
        }
        frontier = frontier
            .into_iter()
            .flat_map(|n| buttons.iter().map(move |b| b.apply(n)))
            .filter(|&r| r < LIMIT && insert(r))
            .collect();
    }

    (0..LIMIT).filter(|&i| seen[i as usize]).sum()
}

pub fn part1(input: &str) -> u64 {
    reachable_sum(input, 3)
}

pub fn part2(input: &str) -> u64 {
    reachable_sum(input, usize::MAX)
}

#[cfg(test)]
mod tests {
    #[test]
    fn part1() {
        assert_eq!(super::part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}
