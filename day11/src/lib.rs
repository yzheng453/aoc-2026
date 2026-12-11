use std::collections::HashSet;

pub type Input = Vec<(Instruction, Option<Condition>)>;
pub type Output = i64;

pub enum Instruction {
    Add(i64),
    Sub(i64),
}

pub enum Condition {
    Gt(i64),
    Lt(i64),
}

pub fn part1(input: Input) -> Output {
    input
        .iter()
        .fold(2026, |acc, (instruction, condition)| match condition {
            Some(Condition::Lt(value)) if acc >= *value => acc,
            Some(Condition::Gt(value)) if acc <= *value => acc,
            _ => match instruction {
                Instruction::Add(op) => acc + *op,
                Instruction::Sub(op) => *op - acc,
            },
        })
}

pub fn part2(input: Input) -> Output {
    input
        .iter()
        .rev()
        .fold(
            HashSet::from([2026 as i64]),
            |accs, (instruction, condition)| {
                let mut prev_accs = HashSet::new();
                for acc in accs {
                    let prev_acc = match instruction {
                        Instruction::Add(op) => acc - *op,
                        Instruction::Sub(op) => *op - acc,
                    };

                    match condition {
                        Some(Condition::Lt(value)) => {
                            if prev_acc < *value {
                                prev_accs.insert(prev_acc);
                            }
                            if acc >= *value {
                                prev_accs.insert(acc);
                            }
                        }
                        Some(Condition::Gt(value)) => {
                            if prev_acc > *value {
                                prev_accs.insert(prev_acc);
                            }
                            if acc <= *value {
                                prev_accs.insert(acc);
                            }
                        }
                        None => {
                            prev_accs.insert(prev_acc);
                        }
                    };
                }
                println!("{}", prev_accs.len());
                prev_accs
            },
        )
        .len() as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use regex::Regex;
    use std::fs;
    use test_case::test_case;

    fn parse_input(input_str: &str) -> Input {
        let re_add = Regex::new(r"acc = acc \+ ([+\-\d]+)").unwrap();
        let re_sub = Regex::new(r"acc = ([+\-\d]+) - acc").unwrap();
        let re_cond = Regex::new(r"if acc ([<>]) ([+\-\d]+)").unwrap();
        input_str
            .lines()
            .map(|line| {
                let instruction = if let Some(cap) = re_add.captures(line) {
                    Instruction::Add(cap[1].parse().unwrap())
                } else if let Some(cap) = re_sub.captures(line) {
                    Instruction::Sub(cap[1].parse().unwrap())
                } else {
                    panic!("{}", line)
                };

                let condition = re_cond.captures(line).map(|cap| {
                    let value = cap[2].parse().unwrap();
                    match &cap[1] {
                        "<" => Condition::Lt(value),
                        ">" => Condition::Gt(value),
                        _ => panic!("{}", line),
                    }
                });
                (instruction, condition)
            })
            .collect()
    }

    #[test_case("input/sample", 3545)]
    #[test_case("input/input", 1997740)]
    fn test_part_1(input_file: &str, expected: Output) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part1(input), expected);
    }

    #[test_case("input/sample", 40)]
    #[test_case("input/input", 0)]
    fn test_part_2(input_file: &str, expected: Output) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part2(input), expected);
    }
}
