use std::collections::HashMap;

pub type Coord = (i64, i64);

#[derive(Clone, Copy)]
pub enum Description<'a> {
    At(Coord),
    From(Coord, &'a str),
    Between(&'a str, &'a str),
}

use Description::*;

pub fn part1(instructions: Vec<(&str, Description)>) -> Coord {
    find_target(instructions, "SHOVEL")
}

pub fn part2(instructions: Vec<(&str, Description)>) -> Coord {
    find_target(instructions, "X")
}

fn find_target(instructions: Vec<(&str, Description)>, target: &str) -> Coord {
    let mut known: HashMap<&str, Coord> = HashMap::new();
    let mut instructions = instructions;
    while true {
        let mut remaining_instructions: Vec<(&str, Description<'_>)> = Vec::new();
        for (location, desc) in instructions.iter() {
            match desc {
                At(coord) => {
                    known.insert(location, *coord);
                }
                From((dx, dy), other) => {
                    if let Some(&(x, y)) = known.get(location) {
                        known.insert(other, (x - dx, y - dy));
                    } else if let Some(&(x, y)) = known.get(other) {
                        known.insert(location, (x + dx, y + dy));
                    } else {
                        remaining_instructions.push((location, *desc));
                    }
                }
                Between(a, b) => {
                    let ka = known.get(a);
                    let kb = known.get(b);
                    let kl = known.get(location);
                    if let Some(&(xa, ya)) = ka
                        && let Some(&(xb, yb)) = kb
                    {
                        known.insert(location, ((xa + xb) / 2, (ya + yb) / 2));
                    } else if let Some(&(xa, ya)) = ka
                        && let Some(&(xl, yl)) = kl
                    {
                        known.insert(b, (xl * 2 - xa, yl * 2 - ya));
                    } else if let Some(&(xb, yb)) = kb
                        && let Some(&(xl, yl)) = kl
                    {
                        known.insert(a, (xl * 2 - xb, yl * 2 - yb));
                    } else {
                        remaining_instructions.push((location, *desc));
                    }
                }
            }
        }
        if instructions.len() == remaining_instructions.len() {
            break;
        }
        instructions = remaining_instructions;
    }
    known[target]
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

    fn parse_input<'a>(input_file: &'a str) -> Vec<(&'a str, Description<'a>)> {
        let re_at = Regex::new(r"(?<location>\w+) is at (?<coord>[0-9+\-,]+)").unwrap();
        let re_from =
            Regex::new(r"(?<location>\w+) is (?<coord>[0-9+\-,]+) from (?<other>\w+)").unwrap();
        let re_between =
            Regex::new(r"(?<location>\w+) is between (?<a>\w+) and (?<b>\w+)").unwrap();
        let mut instructions = Vec::new();
        for line in input_file.lines() {
            if let Some(capture) = re_at.captures(line) {
                let location = capture.name("location").unwrap().as_str();
                let coord = parse_coord(&capture["coord"]);
                instructions.push((location, At(coord)));
            } else if let Some(capture) = re_from.captures(line) {
                let location = capture.name("location").unwrap().as_str();
                let coord = parse_coord(&capture["coord"]);
                let other = capture.name("other").unwrap().as_str();
                instructions.push((location, From(coord, other)));
            } else if let Some(capture) = re_between.captures(line) {
                let location = capture.name("location").unwrap().as_str();
                let a = capture.name("a").unwrap().as_str();
                let b = capture.name("b").unwrap().as_str();
                instructions.push((location, Between(a, b)));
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
