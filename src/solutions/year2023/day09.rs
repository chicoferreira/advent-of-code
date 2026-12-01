fn predict(slice: &[i64]) -> i64 {
    if slice.iter().all(|&x| x == 0) {
        return 0;
    }

    let prediction = predict(
        &slice
            .windows(2)
            .map(|chunks| chunks[1] - chunks[0])
            .collect::<Vec<i64>>(),
    );

    slice.last().expect("slice should not be empty") + prediction
}

fn predict_behind(slice: &[i64]) -> i64 {
    if slice.iter().all(|&x| x == 0) {
        return 0;
    }

    let prediction = predict_behind(
        &slice
            .windows(2)
            .map(|chunks| chunks[1] - chunks[0])
            .collect::<Vec<i64>>(),
    );

    slice.first().expect("slice should not be empty") - prediction
}

fn parse_slices(input: &str) -> Vec<Vec<i64>> {
    input
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|x| x.parse::<i64>().expect("input should be a number"))
                .collect::<Vec<i64>>()
        })
        .collect::<Vec<Vec<i64>>>()
}

fn solve1(slices: &Vec<Vec<i64>>) -> i64 {
    slices.iter().map(|slice| predict(slice)).sum()
}

fn solve2(slices: &Vec<Vec<i64>>) -> i64 {
    slices.iter().map(|slice| predict_behind(slice)).sum()
}

pub fn part1(input: &str) -> u64 {
    solve1(&parse_slices(input)) as u64
}

pub fn part2(input: &str) -> u64 {
    solve2(&parse_slices(input)) as u64
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_prediction() {
        assert_eq!(super::predict(&[0, 3, 6, 9, 12, 15]), 18);
        assert_eq!(super::predict(&[10, 13, 16, 21, 30, 45]), 68);
    }

    #[test]
    fn test_behind_prediction() {
        assert_eq!(super::predict_behind(&[10, 13, 16, 21, 30, 45]), 5);
    }
}
