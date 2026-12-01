struct Mapping {
    destination_start: u64,
    source_start: u64,
    length: u64,
}

impl Mapping {
    fn get_mapping(&self, source: u64) -> Option<u64> {
        if source < self.source_start || source >= self.source_start + self.length {
            return None;
        }
        let offset = source - self.source_start;
        let destination = self.destination_start + offset;
        Some(destination)
    }
}

struct Map {
    mappings: Vec<Mapping>,
}

impl Map {
    fn get_mapping(&self, source: u64) -> u64 {
        for mapping in &self.mappings {
            if let Some(destination) = mapping.get_mapping(source) {
                return destination;
            }
        }

        source
    }
}

struct Almanac {
    seeds: Vec<u64>,
    seed_to_soil_map: Map,
    soil_to_fertilizer_map: Map,
    fertilizer_to_water_map: Map,
    water_to_light_map: Map,
    light_to_temperature_map: Map,
    temperature_to_humidity_map: Map,
    humidity_to_location_map: Map,
}

impl Almanac {
    fn get_location_number(&self, seed: u64) -> u64 {
        let soil = self.seed_to_soil_map.get_mapping(seed);
        let fertilizer = self.soil_to_fertilizer_map.get_mapping(soil);
        let water = self.fertilizer_to_water_map.get_mapping(fertilizer);
        let light = self.water_to_light_map.get_mapping(water);
        let temperature = self.light_to_temperature_map.get_mapping(light);
        let humidity = self.temperature_to_humidity_map.get_mapping(temperature);
        let location = self.humidity_to_location_map.get_mapping(humidity);

        location
    }
}

mod parser {
    use crate::solutions::year2023::day05::{Almanac, Map, Mapping};

    fn parse_seeds(seeds_line: &str) -> Option<Vec<u64>> {
        Some(
            seeds_line
                .split_once(':')?
                .1
                .split_whitespace()
                .filter_map(|seed| seed.trim().parse::<u64>().ok())
                .collect(),
        )
    }

    fn parse_mapping(range_line: &str) -> Option<Mapping> {
        let mut n = range_line.splitn(3, ' ');

        let destination_start = n.next()?.parse::<u64>().ok()?;
        let source_start = n.next()?.parse::<u64>().ok()?;
        let length = n.next()?.parse::<u64>().ok()?;

        Some(Mapping {
            source_start,
            destination_start,
            length,
        })
    }

    fn parse_map(lines_iter: &mut std::str::Lines) -> Map {
        let mut mappings = Vec::new();
        for line in lines_iter.skip(1).take_while(|line| !line.is_empty()) {
            if let Some(mapping) = parse_mapping(line) {
                mappings.push(mapping);
            }
        }
        Map { mappings }
    }

    pub(crate) fn parse_seeds_and_almanac(input: &str) -> Almanac {
        let mut lines = input.lines();
        let seeds_line = &lines.next();
        let seeds = parse_seeds(seeds_line.unwrap()).unwrap();
        lines.next(); // Skip empty line

        let seed_to_soil_map = parse_map(&mut lines);
        let soil_to_fertilizer_map = parse_map(&mut lines);
        let fertilizer_to_water_map = parse_map(&mut lines);
        let water_to_light_map = parse_map(&mut lines);
        let light_to_temperature_map = parse_map(&mut lines);
        let temperature_to_humidity_map = parse_map(&mut lines);
        let humidity_to_location_map = parse_map(&mut lines);

        let almanac = Almanac {
            seeds,
            seed_to_soil_map,
            soil_to_fertilizer_map,
            fertilizer_to_water_map,
            water_to_light_map,
            light_to_temperature_map,
            temperature_to_humidity_map,
            humidity_to_location_map,
        };

        almanac
    }
}

pub fn part1(input: &str) -> u64 {
    solve1(&parser::parse_seeds_and_almanac(input)).unwrap() as u64
}

pub fn part2(input: &str) -> u64 {
    solve2(&parser::parse_seeds_and_almanac(input)).unwrap() as u64
}

fn solve2(almanac: &Almanac) -> Option<u64> {
    almanac
        .seeds
        .chunks(2)
        .flat_map(|pair| {
            let start = pair[0];
            let length = pair[1];
            (start..start + length)
                .map(|seed| almanac.get_location_number(seed))
                .min()
        })
        .min()
}

fn solve1(almanac: &Almanac) -> Option<u64> {
    almanac
        .seeds
        .iter()
        .map(|&seed| almanac.get_location_number(seed))
        .min()
}
