use std::collections::HashMap;

fn parse_input(input_str: &str) -> impl Iterator<Item = i32> {
    input_str.split_whitespace().map(|num_str| {
        num_str
            .parse::<i32>()
            .unwrap_or_else(|_| panic!("Unknown number {}", num_str))
    })
}

fn sorted_ids(input_str: &str) -> Vec<(i32, i32)> {
    let mut counts = HashMap::new();
    for i in parse_input(&input_str) {
        counts.entry(i).and_modify(|c| *c += 1).or_insert(1);
    }

    let mut ids: Vec<(i32, i32)> = counts.into_iter().collect();
    ids.sort_by_key(|&x| std::cmp::Reverse(x.1));
    ids
}

pub fn part1(input_str: String) -> i32 {
    let ids = sorted_ids(&input_str);
    ids.iter().take(3).map(|pair| pair.0).product()
}

pub fn part2(input_str: String) -> i32 {
    let ids = sorted_ids(&input_str);
    ids.iter().rev().take(3).map(|pair| pair.0).product()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use test_case::test_case;

    use crate::{part1, part2};

    #[test_case("input/sample_input.txt", 186276)]
    #[test_case("input/input.txt", 20065374)]
    fn test_part_1(input_file: &str, epxected: i32) {
        let input_str = fs::read_to_string(input_file).unwrap();

        let result = part1(input_str);

        assert_eq!(result, epxected);
    }

    #[test_case("input/sample_input.txt", 193050)]
    #[test_case("input/input.txt", 226130328)]
    fn test_part_2(input_file: &str, epxected: i32) {
        let input_str = fs::read_to_string(input_file).unwrap();

        let result = part2(input_str);

        assert_eq!(result, epxected);
    }
}
