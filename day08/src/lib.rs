use std::collections::HashMap;

pub fn part1(input: (&str, usize, usize)) -> String {
    let (seed, start, length) = input;
    let mut memory = HashMap::new();
    memory.insert(0, Vec::from(seed.as_bytes()));
    String::from_utf8(solve(start - 1, length, &mut memory)).unwrap()
}

pub fn part2(input: (&str, usize, usize)) -> String {
    part1((input.0, input.1 + 100000000000000, input.2))
}

fn step<'a>(k: usize, memory: &'a mut HashMap<usize, Vec<u8>>) -> &'a Vec<u8> {
    if memory.contains_key(&k) {
        return &memory[&k];
    }
    let step = solve(k - 1, k, memory).into_iter().rev().collect();
    memory.insert(k, step);
    &memory[&k]
}

fn solve(start: usize, length: usize, memory: &mut HashMap<usize, Vec<u8>>) -> Vec<u8> {
    let seed_len = memory[&0].len();
    let k_left = solve_k(start, seed_len);
    let mut result = Vec::with_capacity(length);
    let mut k = k_left;
    while result.len() < length {
        let left = if k != 0 {
            seed_len + (k - 1) * k / 2
        } else {
            0
        };
        let right = if k != 0 { left + k } else { seed_len };
        let step_k = step(k, memory);
        for i in left.max(start)..right.min(start + length) {
            result.push(step_k[i - left]);
        }
        k += 1;
    }
    result
}

fn solve_k(position: usize, seed_len: usize) -> usize {
    if position < seed_len {
        0
    } else {
        ((((8 * (position - seed_len) + 1) as f64).sqrt() + 1.0) / 2.0).trunc() as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use regex::Regex;
    use std::fs;
    use test_case::test_case;

    fn parse_input<'a>(input_file: &'a str) -> (&'a str, usize, usize) {
        let re_seed = Regex::new(r"Seed: (?<seed>\w+)").unwrap();
        let re_num = Regex::new(r"Password \w+: (?<number>\d+)").unwrap();
        let mut iter = input_file.lines();
        let cap_seed = re_seed.captures(iter.next().unwrap()).unwrap();
        let seed = cap_seed.name("seed").unwrap().as_str();
        let start = re_num
            .captures(iter.next().unwrap())
            .unwrap()
            .name("number")
            .unwrap()
            .as_str()
            .parse()
            .unwrap();
        let length = re_num
            .captures(iter.next().unwrap())
            .unwrap()
            .name("number")
            .unwrap()
            .as_str()
            .parse()
            .unwrap();
        (seed, start, length)
    }

    #[test_case("input/sample", "dceacbed")]
    #[test_case("input/input", "tbqvkptbqjfqvftb")]
    fn test_part_1(input_file: &str, expected: &str) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part1(input), expected);
    }

    #[test_case("input/sample", "edebcaac")]
    #[test_case("input/input", "fkpttfvqjfkpqbqj")]
    fn test_part_2(input_file: &str, expected: &str) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part2(input), expected);
    }
}
