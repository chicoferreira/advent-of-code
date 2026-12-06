struct Grid<'a> {
    bytes: &'a [u8],
    stride: usize,
}

impl<'a> Grid<'a> {
    fn new(input: &'a str) -> Self {
        let width = input.find('\n').unwrap_or(input.len());
        let stride = width + 1; // each row also has '\n'
        Grid {
            bytes: input.as_bytes(),
            stride,
        }
    }

    fn is_tree(&self, x: usize, y: usize) -> bool {
        self.bytes.get(y * self.stride + x) == Some(&b'#')
    }

    fn trees(&self) -> Vec<(usize, usize)> {
        self.bytes
            .iter()
            .enumerate()
            .filter(|&(_, &byte)| byte == b'#')
            .map(|(index, _)| (index % self.stride, index / self.stride))
            .collect()
    }
}

pub fn part1(input: &str) -> u64 {
    let grid = Grid::new(input);
    let trees = grid.trees();
    let mut count = 0;

    for (n, &(x, y)) in trees.iter().enumerate() {
        for &(x2, y2) in &trees[n + 1..] {
            if y2 != y {
                break; // end of the row
            }

            let side = x2 - x;
            if grid.is_tree(x, y + side) && grid.is_tree(x2, y + side) {
                count += 1;
            }
        }
    }

    count
}

pub fn part2(input: &str) -> u64 {
    let grid = Grid::new(input);
    let trees = grid.trees();
    let mut count = 0;

    for (n, &(x, y)) in trees.iter().enumerate() {
        for &(x2, y2) in &trees[n + 1..] {
            let dy = y2 - y;
            if dy > x {
                // the left point would be out of bounds with the rest of the points so we can break here
                break;
            }

            // only if x2 is at the right of x, so each square is only counted once
            if x2 <= x {
                continue;
            }

            let dx = x2 - x;
            if grid.is_tree(x - dy, y + dx) && grid.is_tree(x2 - dy, y2 + dx) {
                count += 1;
            }
        }
    }

    count
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    #[test]
    fn part1() {
        assert_eq!(super::part1("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(super::part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(super::part1(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(super::part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
        assert_eq!(super::part1("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(super::part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(super::part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"), 2);
        assert_eq!(super::part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
        assert_eq!(super::part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
        assert_eq!(super::part1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn part2() {
        assert_eq!(super::part2("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(super::part2(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(super::part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
        assert_eq!(super::part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."), 1);
        assert_eq!(super::part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"), 6);
        assert_eq!(super::part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."), 6);
        assert_eq!(super::part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
        assert_eq!(super::part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"), 196);
    }
}
