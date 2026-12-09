use std::{collections::VecDeque, ops::Add};

#[derive(Clone, Copy)]
pub enum Tile {
    Obstruction,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

use Tile::*;

type Mainboard = Vec<Vec<Option<Tile>>>;

#[derive(Copy, Clone)]
struct Coord(i64, i64);

impl Add<Direction> for Coord {
    type Output = Self;

    fn add(self, direction: Direction) -> Self {
        let d = match direction {
            Up => (-1, 0),
            Down => (1, 0),
            Left => (0, -1),
            Right => (0, 1),
        };
        Coord(self.0 + d.0, self.1 + d.1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

use Direction::*;

const DIRECTIONS: [Direction; 4] = [Up, Down, Left, Right];

fn can_connect(tile_opt: Option<Tile>, direction_from: Direction) -> bool {
    match tile_opt {
        None => true,
        Some(tile) => connected(tile, direction_from),
    }
}

fn connected(tile: Tile, direction_from: Direction) -> bool {
    match (tile, direction_from) {
        (Vertical, Up) | (Vertical, Down) => true,
        (Horizontal, Left) | (Horizontal, Right) => true,
        (BelowRight, Up) | (BelowRight, Left) => true,
        (BelowLeft, Up) | (BelowLeft, Right) => true,
        (AboveRight, Down) | (AboveRight, Left) => true,
        (AboveLeft, Down) | (AboveLeft, Right) => true,
        _ => false,
    }
}

pub fn part1(mut mb: Mainboard) -> u64 {
    let mut queue: VecDeque<Coord> = mb
        .iter()
        .enumerate()
        .flat_map(|(x, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(y, tile)| tile.as_ref().map(|_| Coord(x as i64, y as i64)))
        })
        .collect();
    queue.push_back(Coord(0, -1));
    queue.push_back(Coord(0, mb[0].len() as i64));
    queue.push_back(Coord(mb.len() as i64, 0));
    queue.push_back(Coord(mb.len() as i64, mb[0].len() as i64));

    while let Some(old_coord) = queue.pop_back() {
        for search_direction in DIRECTIONS {
            let coord = old_coord + search_direction;
            if let Some(None) = get(&mb, coord) {
                let mut d_can_connect = Vec::new();
                let mut d_connected = Vec::new();
                for d in DIRECTIONS {
                    let neighbor_coord = coord + d;
                    match get(&mb, neighbor_coord) {
                        None => {
                            // Out of boundary
                        }
                        Some(None) => {
                            d_can_connect.push(d);
                        }
                        Some(Some(tile)) => {
                            if connected(tile, d) {
                                d_can_connect.push(d);
                                d_connected.push(d);
                            }
                        }
                    };
                }
                if d_connected.len() == 2 {
                    *get_mut(&mut mb, coord).unwrap() = Some(direction_to_tile(d_connected));
                    queue.push_back(coord);
                    continue;
                }
                if d_can_connect.len() == 2 {
                    *get_mut(&mut mb, coord).unwrap() = Some(direction_to_tile(d_can_connect));
                    queue.push_back(coord);
                    continue;
                }
            }
        }
    }

    for row in mb.iter() {
        for tile_opt in row.iter() {
            let char = match tile_opt {
                None => '.',
                Some(tile) => match tile {
                    Obstruction => '#',
                    Vertical => '|',
                    Horizontal => '-',
                    BelowRight => 'F',
                    BelowLeft => '7',
                    AboveRight => 'L',
                    AboveLeft => 'J',
                },
            };
            print!("{}", char);
        }
        println!()
    }

    mb.iter()
        .enumerate()
        .flat_map(|(x, row)| {
            row.iter()
                .enumerate()
                .flat_map(move |(y, tile_opt)| tile_opt.map(|tile| printing_time(x, y, tile)))
        })
        .sum()
}

fn printing_time(x: usize, y: usize, tile: Tile) -> u64 {
    let factor = (1 + x + y * 1000) as u64;
    let trace_time = match tile {
        Vertical => 2,
        Horizontal => 3,
        BelowRight => 5,
        BelowLeft => 7,
        AboveRight => 11,
        AboveLeft => 13,
        Obstruction => 0,
    };
    factor * trace_time
}

fn direction_to_tile(directions: Vec<Direction>) -> Tile {
    match (directions[0], directions[1]) {
        (Up, Down) => Vertical,
        (Up, Left) => AboveLeft,
        (Up, Right) => AboveRight,
        (Down, Left) => BelowLeft,
        (Down, Right) => BelowRight,
        (Left, Right) => Horizontal,
        _ => panic!(),
    }
}

fn get_mut(mb: &mut Mainboard, coord: Coord) -> Option<&mut Option<Tile>> {
    usize::try_from(coord.0)
        .ok()
        .and_then(|x| mb.get_mut(x))
        .and_then(|row| usize::try_from(coord.1).ok().and_then(|y| row.get_mut(y)))
}

fn get(mb: &Mainboard, coord: Coord) -> Option<Option<Tile>> {
    usize::try_from(coord.0)
        .ok()
        .and_then(|x| mb.get(x))
        .and_then(|row| usize::try_from(coord.1).ok().and_then(|y| row.get(y)))
        .cloned()
}

pub fn part2(mut mb: Mainboard) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Tile::*;
    use std::fs;
    use test_case::test_case;

    fn parse_input<'a>(input_file: &'a str) -> Mainboard {
        input_file
            .lines()
            .map(|line| {
                line.bytes()
                    .map(|b| match b {
                        b'#' => Some(Obstruction),
                        b'.' => None,
                        b'|' => Some(Vertical),
                        b'-' => Some(Horizontal),
                        b'F' => Some(BelowRight),
                        b'7' => Some(BelowLeft),
                        b'L' => Some(AboveRight),
                        b'J' => Some(AboveLeft),
                        _ => panic!("Unknown tile {}", b),
                    })
                    .collect()
            })
            .collect()
    }

    #[test_case("input/sample", 290521)]
    #[test_case("input/sample0", 50104)]
    #[test_case("input/sample1", 1853455)]
    #[test_case("input/input", 8028864417)]
    fn test_part_1(input_file: &str, expected: u64) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part1(input), expected);
    }

    #[test_case("input/sample", 0)]
    #[test_case("input/input", 0)]
    fn test_part_2(input_file: &str, expected: u64) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part2(input), expected);
    }
}
