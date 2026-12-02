use std::collections::HashMap;

#[derive(Clone, Copy)]
enum Color {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

fn parse_input(input_str: &str) -> impl Iterator<Item = Color> {
    input_str.as_bytes().iter().map(|&b| match b {
        b'r' => Color::R,
        b'o' => Color::O,
        b'y' => Color::Y,
        b'g' => Color::G,
        b'b' => Color::B,
        b'v' => Color::V,
        _ => panic!(),
    })
}

pub fn part1(input_str: String) -> i32 {
    let (_, distance) =
        parse_input(&input_str).fold((Color::R, 0), |(color, distance), next_color| {
            let d = (next_color as i32 - color as i32).rem_euclid(6);
            let d = if d == 0 { 6 } else { d };
            (next_color, distance + d)
        });
    distance
}

pub fn part2(input_str: String) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use test_case::test_case;

    use crate::{part1, part2};

    #[test_case("input/input_0.txt", 11)]
    #[test_case("input/input_1.txt", 30)]
    #[test_case("input/input_2.txt", 35)]
    #[test_case("input/input.txt", 3604)]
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
