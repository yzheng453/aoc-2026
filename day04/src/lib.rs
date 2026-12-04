#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

pub type Barcode = Vec<Option<Color>>;

fn solve_barcode(barcode: &Barcode) -> u64 {
    for seq in 1..=barcode.len() {
        if (0..seq).all(|start| {
            let mut color = None;
            for i in (start..barcode.len()).step_by(seq) {
                color = match (color, barcode[i]) {
                    (_, None) => color,
                    (Some(c1), Some(c2)) => {
                        if c1 == c2 {
                            Some(c2)
                        } else {
                            return false;
                        }
                    }
                    (None, Some(c)) => Some(c),
                }
            }
            true
        }) {
            return seq as u64;
        }
    }
    panic!("Cannot solve {:?}", barcode)
}

pub fn part1(barcodes: &[Barcode]) -> u64 {
    barcodes.iter().map(solve_barcode).sum()
}

pub fn part2(barcode: &[Barcode]) -> u64 {
    solve_barcode(&barcode.iter().flat_map(|row| row.iter().copied()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Color::*;
    use std::fs;
    use test_case::test_case;

    fn parse_input(input_file: &str) -> Vec<Vec<Option<Color>>> {
        let str = fs::read_to_string(input_file).unwrap();
        str.split_whitespace()
            .map(|line| {
                line.as_bytes()
                    .iter()
                    .map(|&b| match b {
                        b'r' => Some(R),
                        b'o' => Some(O),
                        b'y' => Some(Y),
                        b'g' => Some(G),
                        b'b' => Some(B),
                        b'v' => Some(V),
                        b'?' => None,
                        _ => panic!(),
                    })
                    .collect()
            })
            .collect()
    }

    #[test_case("input/sample0", 16)]
    #[test_case("input/input", 8135)]
    fn test_part_1(input_file: &str, expected: u64) {
        let input = parse_input(input_file);
        assert_eq!(part1(&input), expected);
    }

    #[test_case("input/sample1", 16)]
    #[test_case("input/input", 1782)]
    fn test_part_2(input_file: &str, expected: u64) {
        let input = parse_input(input_file);
        assert_eq!(part2(&input), expected);
    }
}
