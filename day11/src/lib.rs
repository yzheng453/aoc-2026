use std::collections::HashSet;

pub type Input = Vec<(Instruction, Option<Condition>)>;
pub type Output = i64;

#[derive(Clone, Copy)]
pub enum Instruction {
    Add(i64),
    Sub(i64),
}

#[derive(Clone, Copy)]
pub enum Condition {
    Gt(i64),
    Lt(i64),
}

pub fn part1(input: Input) -> Output {
    input.iter().fold(2026, apply_instruction)
}

fn apply_instruction(acc: i64, (instruction, condition): &(Instruction, Option<Condition>)) -> i64 {
    match condition {
        Some(Condition::Lt(value)) if acc >= *value => acc,
        Some(Condition::Gt(value)) if acc <= *value => acc,
        _ => match instruction {
            Instruction::Add(op) => acc + *op,
            Instruction::Sub(op) => *op - acc,
        },
    }
}

fn check_instruction(from: &[i64], to: &[i64], i: &(Instruction, Option<Condition>)) -> bool {
    let to: HashSet<_> = to.iter().cloned().collect::<HashSet<_>>();
    from.iter().all(|&a| {
        let after = apply_instruction(a, i);
        if !to.contains(&after) {
            println!("{}", a);
            false
        } else {
            true
        }
    })
}

pub fn part2(input: Input) -> Output {
    input
        .iter()
        .rev()
        .fold(Vec::from([2026_i64]), |accs, (instruction, condition)| {
            println!("{}", accs.len());
            match condition {
                Some(Condition::Lt(value)) => {
                    let s1 = &accs[accs.partition_point(|acc| *acc < *value)..];
                    let s2: Vec<i64> = match instruction {
                        Instruction::Add(op) => accs
                            [..accs.partition_point(|acc| *acc - *op < *value)]
                            .iter()
                            .map(|acc| *acc - *op)
                            .collect(),
                        Instruction::Sub(op) => accs
                            [accs.partition_point(|acc| *op - *acc >= *value)..]
                            .iter()
                            .rev()
                            .map(|acc| *op - *acc)
                            .collect(),
                    };

                    let mut result: Vec<i64> = Vec::with_capacity(s1.len() + s2.len());

                    let mut i = 0;
                    let mut j = 0;
                    while (i < s1.len()) && (j < s2.len()) {
                        if s1[i] < s2[j] {
                            result.push(s1[i]);
                            i += 1;
                        } else if s1[i] > s2[j] {
                            result.push(s2[j]);
                            j += 1;
                        } else {
                            result.push(s1[i]);
                            i += 1;
                            j += 1;
                        }
                    }

                    while i < s1.len() {
                        result.push(s1[i]);
                        i += 1;
                    }

                    while j < s2.len() {
                        result.push(s2[j]);
                        j += 1;
                    }
                    debug_assert!(check_instruction(
                        &result,
                        &accs,
                        &(*instruction, *condition)
                    ));
                    result
                }
                Some(Condition::Gt(value)) => {
                    let s1 = &accs[..accs.partition_point(|acc| *acc <= *value)];
                    let s2: Vec<i64> = match instruction {
                        Instruction::Add(op) => accs
                            [accs.partition_point(|acc| *acc - *op <= *value)..]
                            .iter()
                            .map(|acc| *acc - *op)
                            .collect(),
                        Instruction::Sub(op) => accs
                            [..accs.partition_point(|acc| *op - *acc > *value)]
                            .iter()
                            .rev()
                            .map(|acc| *op - *acc)
                            .collect(),
                    };

                    let mut result: Vec<i64> = Vec::with_capacity(s1.len() + s2.len());

                    let mut i = 0;
                    let mut j = 0;
                    while (i < s1.len()) && (j < s2.len()) {
                        if s1[i] < s2[j] {
                            result.push(s1[i]);
                            i += 1;
                        } else if s1[i] > s2[j] {
                            result.push(s2[j]);
                            j += 1;
                        } else {
                            result.push(s1[i]);
                            i += 1;
                            j += 1;
                        }
                    }

                    while i < s1.len() {
                        result.push(s1[i]);
                        i += 1;
                    }

                    while j < s2.len() {
                        result.push(s2[j]);
                        j += 1;
                    }
                    debug_assert!(check_instruction(
                        &result,
                        &accs,
                        &(*instruction, *condition)
                    ));
                    result
                }
                None => match instruction {
                    Instruction::Add(op) => accs.iter().map(|acc| *acc - *op).collect(),
                    Instruction::Sub(op) => accs.iter().rev().map(|acc| *op - *acc).collect(),
                },
            }
        })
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
