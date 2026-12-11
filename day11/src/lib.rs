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

fn ge((l, r): (i64, i64), v: i64) -> Option<(i64, i64)> {
    if v <= l {
        Some((l, r))
    } else if (l < v) && (v < r) {
        Some((v, r))
    } else {
        None
    }
}

fn gt((l, r): (i64, i64), v: i64) -> Option<(i64, i64)> {
    ge((l, r), v + 1)
}

fn lt((l, r): (i64, i64), v: i64) -> Option<(i64, i64)> {
    if v >= r {
        Some((l, r))
    } else if (l < v) && (v < r) {
        Some((l, v))
    } else {
        None
    }
}

fn le((l, r): (i64, i64), v: i64) -> Option<(i64, i64)> {
    lt((l, r), v + 1)
}

pub fn part2(input: Input) -> Output {
    input
        .iter()
        .rev()
        .fold(
            Vec::from([(2026_i64, 2027_i64)]),
            |intervals, (instruction, condition)| {
                let mut new_intervals: Vec<(i64, i64)> = Vec::new();
                for (l, r) in intervals {
                    match condition {
                        Some(Condition::Lt(value)) => {
                            let pass_through = ge((l, r), *value);
                            if let Some(i) = pass_through {
                                new_intervals.push(i);
                            }
                            let operated = match instruction {
                                Instruction::Add(operand) => {
                                    lt((l - *operand, r - *operand), *value)
                                }
                                Instruction::Sub(operand) => {
                                    lt((*operand - r + 1, *operand - l + 1), *value)
                                }
                            };
                            if let Some(i) = operated {
                                new_intervals.push(i);
                            }
                        }
                        Some(Condition::Gt(value)) => {
                            let pass_through = le((l, r), *value);
                            if let Some(i) = pass_through {
                                new_intervals.push(i);
                            }
                            let operated = match instruction {
                                Instruction::Add(operand) => {
                                    gt((l - *operand, r - *operand), *value)
                                }
                                Instruction::Sub(operand) => {
                                    gt((*operand - r + 1, *operand - l + 1), *value)
                                }
                            };
                            if let Some(i) = operated {
                                new_intervals.push(i);
                            }
                        }
                        None => match instruction {
                            Instruction::Add(operand) => {
                                new_intervals.push((l - *operand, r - *operand));
                            }
                            Instruction::Sub(operand) => {
                                new_intervals.push((*operand - r + 1, *operand - l + 1))
                            }
                        },
                    };
                }
                new_intervals.sort();
                let mut result: Vec<(i64, i64)> = Vec::with_capacity(new_intervals.len());
                for (l, r) in new_intervals {
                    if let Some((ll, lr)) = result.last()
                        && *lr >= l
                    {
                        *result.last_mut().unwrap() = (*ll, r.max(*lr));
                    } else {
                        result.push((l, r));
                    }
                }
                result
            },
        )
        .iter()
        .map(|&(l, r)| r - l)
        .sum()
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
    #[test_case("input/input", 217035305109676)]
    fn test_part_2(input_file: &str, expected: Output) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part2(input), expected);
    }
}
