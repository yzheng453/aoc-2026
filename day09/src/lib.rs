use std::{
    collections::{HashMap, VecDeque},
    ops::Add,
};

#[derive(Clone, Copy, PartialEq, Eq)]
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

#[derive(Copy, Clone, Hash, PartialEq, Eq)]
struct Coord(i64, i64);

type SafeCoord = (usize, usize);

impl Add<Direction> for Coord {
    type Output = Self;

    fn add(self, direction: Direction) -> Self {
        let d = direction_to_delta(direction);
        Coord(self.0 + d.0, self.1 + d.1)
    }
}

fn direction_to_delta(d: Direction) -> (i64, i64) {
    match d {
        Up => (-1, 0),
        Down => (1, 0),
        Left => (0, -1),
        Right => (0, 1),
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
                    *get_mut(&mut mb, coord).unwrap() = Some(direction_to_tile(&d_connected));
                    queue.push_back(coord);
                    continue;
                }
                if d_can_connect.len() == 2 {
                    *get_mut(&mut mb, coord).unwrap() = Some(direction_to_tile(&d_can_connect));
                    queue.push_back(coord);
                    continue;
                }
            }
        }
    }

    print_mb(&mb);
    total_printing_time(&mb)
}

fn print_mb(mb: &Mainboard) {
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
    println!()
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

fn total_printing_time(mb: &Mainboard) -> u64 {
    mb.iter()
        .enumerate()
        .flat_map(|(x, row)| {
            row.iter()
                .enumerate()
                .flat_map(move |(y, tile_opt)| tile_opt.map(|tile| printing_time(x, y, tile)))
        })
        .sum()
}

fn direction_to_tile(directions: &[Direction]) -> Tile {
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
    let mut parent = HashMap::new();
    for (x, row) in mb.iter().enumerate() {
        for (y, tile_opt) in row.iter().enumerate() {
            if !tile_opt.is_some_and(|tile| tile == Obstruction) {
                parent.insert((x, y), (x, y));
            }
        }
    }

    let mut total_pieces = parent.len();

    for (x, row) in mb.iter().enumerate() {
        for (y, tile_opt) in row.iter().enumerate() {
            if let Some(tile) = tile_opt {
                match tile {
                    Obstruction => {}
                    Vertical => {
                        merge(&mut parent, &mut total_pieces, (x, y), Up);
                        merge(&mut parent, &mut total_pieces, (x, y), Down);
                    }
                    Horizontal => {
                        merge(&mut parent, &mut total_pieces, (x, y), Left);
                        merge(&mut parent, &mut total_pieces, (x, y), Right);
                    }
                    BelowRight => {
                        merge(&mut parent, &mut total_pieces, (x, y), Down);
                        merge(&mut parent, &mut total_pieces, (x, y), Right);
                    }
                    BelowLeft => {
                        merge(&mut parent, &mut total_pieces, (x, y), Down);
                        merge(&mut parent, &mut total_pieces, (x, y), Left);
                    }
                    AboveRight => {
                        merge(&mut parent, &mut total_pieces, (x, y), Up);
                        merge(&mut parent, &mut total_pieces, (x, y), Right);
                    }
                    AboveLeft => {
                        merge(&mut parent, &mut total_pieces, (x, y), Up);
                        merge(&mut parent, &mut total_pieces, (x, y), Left);
                    }
                }
            }
        }
    }
    let mut updated = true;
    let n = mb.len();
    let m = mb[0].len();
    while updated {
        updated = false;

        for x in 0..n {
            for y in 0..m {
                if mb[x][y].is_none() {
                    let coord = Coord(x as i64, y as i64);
                    let mut d_can_connect = Vec::new();
                    let mut d_connected = Vec::new();
                    for d in DIRECTIONS {
                        let neighbor_coord = coord + d;
                        match get(&mb, neighbor_coord) {
                            None => {
                                // Out of boundary
                            }
                            Some(None) => {
                                let nc = (neighbor_coord.0 as usize, neighbor_coord.1 as usize);
                                if (find(&mut parent, (x, y)) != find(&mut parent, nc))
                                    || total_pieces == 1
                                {
                                    d_can_connect.push(d);
                                }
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
                        *get_mut(&mut mb, coord).unwrap() = Some(direction_to_tile(&d_connected));
                        updated = true;
                        continue;
                    }
                    if d_can_connect.len() == 2 {
                        *get_mut(&mut mb, coord).unwrap() = Some(direction_to_tile(&d_can_connect));
                        updated = true;
                        for d in d_can_connect {
                            merge(&mut parent, &mut total_pieces, (x, y), d);
                        }
                        continue;
                    }
                }
            }
        }
    }

    print_mb(&mb);
    total_printing_time(&mb)
}

fn merge(
    parent: &mut HashMap<SafeCoord, SafeCoord>,
    total_pieces: &mut usize,
    c: SafeCoord,
    d: Direction,
) -> bool {
    let d = direction_to_delta(d);
    let other = ((c.0 as i64 + d.0) as usize, (c.1 as i64 + d.1) as usize);
    let parent_c = find(parent, c);
    let parent_other = find(parent, other);
    if parent_c == parent_other {
        return false;
    }
    parent.insert(parent_other, parent_c);
    *total_pieces -= 1;
    true
}

fn find(parent: &mut HashMap<SafeCoord, SafeCoord>, c: SafeCoord) -> SafeCoord {
    let mut p = c;
    let mut q = parent[&c];
    while p != q {
        p = q;
        q = parent[&p];
    }
    let result = p;
    p = c;
    while p != result {
        q = parent[&p];
        parent.insert(p, result);
        p = q;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test_case("input/sample", 662985)]
    #[test_case("input/sample1", 2663193)]
    #[test_case("input/input", 0)]
    fn test_part_2(input_file: &str, expected: u64) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part2(input), expected);
    }
}
