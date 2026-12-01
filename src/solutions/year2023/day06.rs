struct Race {
    time: u64,
    distance: u64, // record
}

impl Race {
    fn get_number_of_ways_record_beaten(&self) -> u64 {
        let delta = ((self.time * self.time - 4 * self.distance) as f64).sqrt();
        let n1 = (self.time as f64 - delta) / 2f64;
        let n2 = (self.time as f64 + delta) / 2f64;

        (n2.ceil() - 1f64 - n1.floor()) as u64
    }
}

/// The numbers after `Time:` and `Distance:`.
fn parse(input: &str) -> (Vec<&str>, Vec<&str>) {
    let mut lines = input
        .lines()
        .map(|line| line.split_whitespace().skip(1).collect());
    (lines.next().unwrap(), lines.next().unwrap())
}

pub fn part1(input: &str) -> u64 {
    let (times, distances) = parse(input);
    times
        .iter()
        .zip(distances)
        .map(|(time, distance)| Race {
            time: time.parse().unwrap(),
            distance: distance.parse().unwrap(),
        })
        .map(|race| race.get_number_of_ways_record_beaten())
        .product()
}

pub fn part2(input: &str) -> u64 {
    let (times, distances) = parse(input);
    let race = Race {
        time: times.concat().parse().unwrap(),
        distance: distances.concat().parse().unwrap(),
    };
    race.get_number_of_ways_record_beaten()
}

#[cfg(test)]
mod tests {
    use super::Race;

    #[test]
    fn test_get_number_of_ways_record_beaten() {
        let race = Race {
            time: 7,
            distance: 9,
        };
        assert_eq!(race.get_number_of_ways_record_beaten(), 4);

        let race = Race {
            time: 15,
            distance: 40,
        };
        assert_eq!(race.get_number_of_ways_record_beaten(), 8);

        let race = Race {
            time: 30,
            distance: 200,
        };
        assert_eq!(race.get_number_of_ways_record_beaten(), 9);
    }
}
