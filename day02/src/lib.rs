use std::{collections::HashMap, hash::Hash};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

use Color::*;

fn parse_input(input_str: &str) -> impl Iterator<Item = Color> {
    input_str.as_bytes().iter().map(|&b| match b {
        b'r' => R,
        b'o' => O,
        b'y' => Y,
        b'g' => G,
        b'b' => B,
        b'v' => V,
        _ => panic!(),
    })
}

fn step(from: Color, to: Color) -> i32 {
    let d = (to as i32 - from as i32).rem_euclid(6);
    if d == 0 { 6 } else { d }
}

pub fn part1(input_str: String) -> i32 {
    let (_, distance) = parse_input(&input_str).fold((R, 0), |(color, distance), next_color| {
        (next_color, distance + step(color, next_color))
    });
    distance
}

pub fn part2(input_str: String) -> i32 {
    let mut count = HashMap::new();
    for color in parse_input(&input_str) {
        count.entry(color).and_modify(|c| *c += 1).or_insert(1);
    }
    let count = count;
    let (_, distance) = [R, V, B, G, Y, O]
        .iter()
        .fold((R, 0), |(color, distance), &next_color| {
            match count.get(&next_color) {
                Some(&c) => (next_color, step(color, next_color) + (c - 1) * 6 + distance),
                None => (color, distance),
            }
        });
    distance
}

#[cfg(test)]
mod tests {
    use std::fs;
    use test_case::test_case;

    use crate::{part1, part2};

    #[test_case("input/input_0.txt", 11)]
    #[test_case("input/input_1.txt", 30)]
    #[test_case("input/input_2.txt", 35)]
    #[test_case("input/input.txt", 3604)]
    fn test_part_1(input_file: &str, epxected: i32) {
        let input_str = fs::read_to_string(input_file).unwrap();

        let result = part1(input_str);

        assert_eq!(result, epxected);
    }

    #[test_case("input/input_3.txt", 33)]
    #[test_case("input/input_4.txt", 55)]
    #[test_case("input/input_5.txt", 103)]
    #[test_case("input/input.txt", 5965)]
    fn test_part_2(input_file: &str, epxected: i32) {
        let input_str = fs::read_to_string(input_file).unwrap();

        let result = part2(input_str);

        assert_eq!(result, epxected);
    }
}
