use crate::Position::{Ground, Tree};

#[derive(PartialEq, Eq)]
pub enum Position {
    Tree,
    Ground,
}

pub type Map = Vec<Vec<Position>>;

pub fn part1(map: Map) -> u64 {
    let mut count = 0;
    for (x0, row) in map.iter().enumerate() {
        for (y0, p0) in row.iter().enumerate() {
            if *p0 == Ground {
                continue;
            }
            for (y1, p1) in row.iter().enumerate().skip(y0 + 1) {
                if *p1 == Ground {
                    continue;
                }

                let x1 = y1 - y0 + x0;
                if let Some(row1) = map.get(x1)
                    && *row1.get(y0).unwrap() == Tree
                    && *row1.get(y1).unwrap() == Tree
                {
                    count += 1;
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use core::panic;
    use std::fs;
    use test_case::test_case;

    use crate::{
        Map,
        Position::{Ground, Tree},
        part1,
    };

    fn parse_input(input_file: &str) -> Map {
        let str = fs::read_to_string(input_file).unwrap();
        str.split_whitespace()
            .map(|row| {
                row.bytes()
                    .map(|b| match b {
                        b'#' => Tree,
                        b'.' => Ground,
                        _ => panic!(),
                    })
                    .collect()
            })
            .collect()
    }

    #[test_case("input/sample0", 1)]
    #[test_case("input/sample1", 2)]
    #[test_case("input/sample2", 5)]
    #[test_case("input/sample3", 30)]
    #[test_case("input/input", 366)]
    fn test_part_1(input_file: &str, expected: u64) {
        let input = parse_input(input_file);
        assert_eq!(part1(input), expected);
    }
}
