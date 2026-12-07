use std::collections::{HashSet, VecDeque};

pub enum Operation {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Oct,
    Bksp,
}

fn apply_op(value: u64, op: &Operation) -> u64 {
    match *op {
        Operation::Append(d) => value * 10 + d,
        Operation::Multiply(m) => value * m,
        Operation::Divide(d) => value / d,
        Operation::Replace { from, to } => {
            if (from == 0) && (value == 0) {
                to
            } else {
                let mut old = value;
                let mut new = 0;
                let mut magnitude = 1;
                while old > 0 {
                    let last_digit = old % 10;
                    let digit = if last_digit == from { to } else { last_digit };
                    new += magnitude * digit;
                    magnitude *= 10;
                    old /= 10;
                }
                new
            }
        }
        Operation::Oct => {
            let mut old = value;
            let mut new = 0;
            let mut magnitude = 1;
            while old > 0 {
                let last_oct = old % 8;
                new += last_oct * magnitude;
                magnitude *= 10;
                old /= 8;
            }
            new
        }
        Operation::Bksp => value / 10,
    }
}

pub fn part1(ops: &[Operation]) -> u64 {
    let mut reachable = Vec::new();
    reachable.push(HashSet::from([0]));
    (0..3)
        .fold(HashSet::from([0]), |last, _step| {
            let mut current = last.clone();
            for &value in last.iter() {
                for op in ops {
                    let next_value = apply_op(value, op);
                    current.insert(next_value);
                }
            }
            current
        })
        .iter()
        .sum()
}

pub fn part2(ops: &[Operation]) -> u64 {
    let mut queue = VecDeque::new();
    queue.push_back(0);
    let mut reachable = HashSet::from([0]);
    while let Some(value) = queue.pop_front() {
        for op in ops {
            let new_value = apply_op(value, op);
            if new_value > 9999 {
                continue;
            }
            if reachable.contains(&new_value) {
                continue;
            }
            reachable.insert(new_value);
            queue.push_back(new_value);
        }
    }
    reachable.iter().sum()
}

#[cfg(test)]
mod tests {
    use crate::Operation::{Append, Bksp, Divide, Multiply, Oct, Replace};

    use super::*;
    use regex::Regex;
    use std::fs;
    use test_case::test_case;

    fn parse_input(input_file: &str) -> Vec<Operation> {
        let re_append = Regex::new(r"\[(?<digit>\d*)\]").unwrap();
        let re_multiply = Regex::new(r"\[\*(?<digit>\d*)\]").unwrap();
        let re_divide = Regex::new(r"\[/(?<digit>\d*)\]").unwrap();
        let re_replace = Regex::new(r"\[(?<from>\d*)->(?<to>\d*)\]").unwrap();
        let re_oct = Regex::new(r"\[oct\]").unwrap();
        let re_bksp = Regex::new(r"\[bksp\]").unwrap();
        let str = fs::read_to_string(input_file).unwrap();
        str.split_whitespace()
            .map(|op_str| {
                if let Some(caps) = re_append.captures(op_str) {
                    return Append(caps["digit"].parse().unwrap());
                }

                if let Some(caps) = re_multiply.captures(op_str) {
                    return Multiply(caps["digit"].parse().unwrap());
                }

                if let Some(caps) = re_divide.captures(op_str) {
                    return Divide(caps["digit"].parse().unwrap());
                }

                if let Some(caps) = re_replace.captures(op_str) {
                    return Replace {
                        from: caps["from"].parse().unwrap(),
                        to: caps["to"].parse().unwrap(),
                    };
                }

                if re_oct.is_match(op_str) {
                    return Oct;
                }

                if re_bksp.is_match(op_str) {
                    return Bksp;
                }

                panic!("Unknown op_str {}", op_str)
            })
            .collect()
    }

    #[test_case("input/sample0", 4268)]
    #[test_case("input/input", 19872)]
    fn test_part_1(input_file: &str, expected: u64) {
        let input = parse_input(input_file);
        assert_eq!(part1(&input), expected);
    }

    #[test_case("input/sample0", 35332647)]
    #[test_case("input/input", 38115539)]
    fn test_part_2(input_file: &str, expected: u64) {
        let input = parse_input(input_file);
        assert_eq!(part2(&input), expected);
    }
}
