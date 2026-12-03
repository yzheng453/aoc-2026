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

#[derive(Clone, Copy)]
struct TreePosition<'a> {
    map: &'a Map,
    coord: (usize, usize),
}

impl Iterator for TreePosition<'_> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let (mut x, mut y) = self.coord;
        while !is_tree(self.map, (x, y)) {
            if x >= self.map.len() {
                return None;
            }
            y += 1;
            if y >= self.map[x].len() {
                x += 1;
                y = 0;
            }
        }
        self.coord = (x, y + 1);
        Some((x, y))
    }
}

fn tree_positions<'a>(map: &'a Map, coord: (usize, usize)) -> TreePosition<'a> {
    TreePosition { map, coord }
}

fn is_tree(map: &Map, p: (usize, usize)) -> bool {
    map.get(p.0)
        .and_then(|row| row.get(p.1))
        .is_some_and(|p| *p == Tree)
}

pub fn part2(map: Map) -> u64 {
    let mut count = 0;
    for tree0 in tree_positions(&map, (0, 0)) {
        for tree1 in tree_positions(&map, (tree0.0, tree0.1 + 1)) {
            // tree1 needs to be the top-right corner
            if tree0.1 >= tree1.1 {
                continue;
            }

            let delta_x = tree1.0 - tree0.0;
            let delta_y = tree1.1 - tree0.1;
            if let Some(tree_bl) = tree0.1.checked_sub(delta_x).map(|y| (tree0.0 + delta_y, y)) {
                let tree_br = (tree_bl.0 + delta_x, tree_bl.1 + delta_y);
                if is_tree(&map, tree_bl) && is_tree(&map, tree_br) {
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
        part1, part2,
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

    #[test_case("input/sample0", 1)]
    #[test_case("input/sample2", 6)]
    #[test_case("input/sample4", 1)]
    #[test_case("input/sample5", 5)]
    #[test_case("input/sample6", 196)]
    #[test_case("input/input", 1696)]
    fn test_part_2(input_file: &str, expected: u64) {
        let input = parse_input(input_file);
        assert_eq!(part2(input), expected);
    }
}
