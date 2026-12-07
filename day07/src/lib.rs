use std::collections::HashMap;

pub type Coord = (i64, i64);

pub enum Description<'a> {
    At(Coord),
    From(Coord, &'a str),
    Between(&'a str, &'a str),
}

pub fn part1(instructions: HashMap<&str, Description>) -> Coord {
    let mut known = HashMap::new();
    sch("SHOVEL", &instructions, &mut known)
}

fn sch<'a>(
    location: &'a str,
    instructions: &'a HashMap<&'a str, Description>,
    known: &mut HashMap<&'a str, Coord>,
) -> Coord {
    if let Some(coord) = known.get(location) {
        return *coord;
    }
    let coord = match instructions[location] {
        Description::At(coord) => coord,
        Description::From(delta, from) => {
            let from_coord = sch(from, instructions, known);
            (from_coord.0 + delta.0, from_coord.1 + delta.1)
        }
        Description::Between(a, b) => {
            let a_coord = sch(a, instructions, known);
            let b_coord = sch(b, instructions, known);
            ((a_coord.0 + b_coord.0) / 2, (a_coord.1 + b_coord.1) / 2)
        }
    };
    known.insert(location, coord);
    coord
}

pub fn part2(instructions: HashMap<&str, Description>) -> Coord {
    todo!()
}

#[cfg(test)]
mod tests {
    use crate::Description::*;

    use super::*;
    use regex::Regex;
    use std::{
        collections::{HashMap, HashSet},
        fs,
    };
    use test_case::test_case;

    fn parse_coord(coord: &str) -> Coord {
        let mut iter = coord.split(',');
        let x = iter.next().unwrap().parse().unwrap();
        let y = iter.next().unwrap().parse().unwrap();
        (x, y)
    }

    fn parse_input<'a>(input_file: &'a str) -> HashMap<&'a str, Description<'a>> {
        let re_at = Regex::new(r"(?<location>\w+) is at (?<coord>[0-9+\-,]+)").unwrap();
        let re_from =
            Regex::new(r"(?<location>\w+) is (?<coord>[0-9+\-,]+) from (?<other>\w+)").unwrap();
        let re_between =
            Regex::new(r"(?<location>\w+) is between (?<a>\w+) and (?<b>\w+)").unwrap();
        let mut instructions = HashMap::new();
        for line in input_file.lines() {
            if let Some(capture) = re_at.captures(line) {
                let location = capture.name("location").unwrap().as_str();
                let coord = parse_coord(&capture["coord"]);
                instructions.insert(location, At(coord));
            } else if let Some(capture) = re_from.captures(line) {
                let location = capture.name("location").unwrap().as_str();
                let coord = parse_coord(&capture["coord"]);
                let other = capture.name("other").unwrap().as_str();
                instructions.insert(location, From(coord, other));
            } else if let Some(capture) = re_between.captures(line) {
                let location = capture.name("location").unwrap().as_str();
                let a = capture.name("a").unwrap().as_str();
                let b = capture.name("b").unwrap().as_str();
                instructions.insert(location, Between(a, b));
            } else {
                panic!("{}", line)
            }
        }
        instructions
    }

    #[test_case("input/sample", (10185, 13797))]
    #[test_case("input/input", (17123, 16607))]
    fn test_part_1(input_file: &str, expected: Coord) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part1(input), expected);
    }

    #[test_case("input/input", (33, 51))]
    fn test_part_2(input_file: &str, expected: Coord) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part2(input), expected);
    }
}
