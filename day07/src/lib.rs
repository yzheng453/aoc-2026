use std::collections::{BTreeMap, BTreeSet};

pub type Coord = (i64, i64);

#[derive(Clone, Copy)]
pub enum Description<'a> {
    At(Coord),
    From(Coord, &'a str),
    Between(&'a str, &'a str),
}

use Description::*;

#[derive(Debug)]
struct Row<'a> {
    coefficients: BTreeMap<&'a str, i64>,
    rhs: Coord,
}

pub fn part1(instructions: Vec<(&str, Description)>) -> Coord {
    solve(instructions, "SHOVEL")
}

pub fn part2(instructions: Vec<(&str, Description)>) -> Coord {
    solve(instructions, "X")
}

fn solve(instructions: Vec<(&str, Description)>, target: &str) -> Coord {
    let mut matrix: Vec<_> = instructions.into_iter().map(to_row).collect();
    let locations: BTreeSet<&str> = matrix
        .iter()
        .flat_map(|row| row.coefficients.keys().cloned())
        .collect();
    let mut pivot_row_index = 0;
    let mut pivot_col_iter = locations.iter();
    while pivot_row_index < matrix.len()
        && let Some(pivot_col) = pivot_col_iter.next()
    {
        if let Some((index, _)) = &matrix
            .iter()
            .enumerate()
            .skip(pivot_row_index)
            .find(|(_, row)| row.coefficients.get(pivot_col).is_some_and(|c| *c != 0))
        {
            matrix.swap(pivot_row_index, *index);
            pivot_row_index += 1;
            let (processed, remaining_rows) = matrix.split_at_mut(pivot_row_index);
            let pivot_row = processed.last().unwrap();
            let c_p = pivot_row.coefficients[pivot_col];
            for row in remaining_rows.iter_mut() {
                if let Some(&c_r) = row.coefficients.get(pivot_col)
                    && c_r != 0
                {
                    let g = gcd(c_p, c_r);
                    let factor_pivot = c_r / g;
                    let factor_row = c_p / g;
                    *row = mul_and_sub(pivot_row, factor_pivot, row, factor_row);
                }
            }
        }
    }
    let mut known: BTreeMap<&str, Coord> = BTreeMap::new();

    'outer: for row in matrix.iter().rev() {
        if let Some((&p, &c_p)) = row.coefficients.iter().find(|(_, c)| **c != 0) {
            let mut rhs = row.rhs;
            for (&other, &c_other) in row.coefficients.iter() {
                if other == p || c_other == 0 {
                    continue;
                }
                if let Some(coord) = known.get(other) {
                    rhs = (rhs.0 - c_other * coord.0, rhs.1 - c_other * coord.1)
                } else {
                    println!("Cannot solve for {}, as {} is also unknown.", p, other);
                    continue 'outer;
                }
            }
            let coord = (rhs.0 / c_p, rhs.1 / c_p);
            println!("{} is {:?}", p, coord);
            known.insert(p, coord);
        }
    }

    known[target]
}

fn mul_and_sub<'a>(row1: &Row<'a>, f1: i64, row2: &Row<'a>, f2: i64) -> Row<'a> {
    let mut coef: BTreeMap<&str, i64> = BTreeMap::new();
    for (k, &v) in row1.coefficients.iter() {
        coef.insert(k, f1 * v);
    }

    for (k, &v) in row2.coefficients.iter() {
        coef.entry(k)
            .and_modify(|c| *c -= f2 * v)
            .or_insert(-f2 * v);
    }

    Row {
        coefficients: coef,
        rhs: (
            row1.rhs.0 * f1 - row2.rhs.0 * f2,
            row1.rhs.1 * f1 - row2.rhs.1 * f2,
        ),
    }
}

fn gcd(x: i64, y: i64) -> i64 {
    let mut a = x;
    let mut b = y;
    let mut c = a % b;
    while c != 0 {
        a = b;
        b = c;
        c = a % b;
    }
    b
}

fn to_row<'a>(instruction: (&'a str, Description<'a>)) -> Row<'a> {
    let (location, desc) = instruction;
    match desc {
        At(coord) => Row {
            coefficients: BTreeMap::from([(location, 1)]),
            rhs: coord,
        },
        From(delta, other) => Row {
            coefficients: BTreeMap::from([(location, 1), (other, -1)]),
            rhs: delta,
        },
        Between(a, b) => Row {
            coefficients: BTreeMap::from([(location, -2), (a, 1), (b, 1)]),
            rhs: (0, 0),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use regex::Regex;
    use std::fs;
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

    #[test_case("input/input", (15118, 10591))]
    fn test_part_2(input_file: &str, expected: Coord) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part2(input), expected);
    }
}
