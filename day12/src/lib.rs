use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use crate::{
    Edge::{Bottom, Left, Right, Top},
    Space::Empty,
};

pub type Input = HashMap<u8, Room>;
pub type Output = u64;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Space {
    Wall,
    Empty,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

pub struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<Space>>,
}

type Coord = (usize, usize);

pub fn part1(input: Input, total_level: usize) -> Output {
    let mut dist = Vec::new();
    dist.push(build_mundane_dist(&input));
    let n = input.values().next().unwrap().mundane.len();
    let mut power = n;
    for level in 0..total_level {
        let last: &HashMap<u8, SubProblem> = &dist[level];
        let next: HashMap<u8, SubProblem> = input
            .iter()
            .map(|(name, room)| (*name, solve(last, power, &room.recursive)))
            .collect();
        println!("{} {}", level, next[&b'T'].dist.len());
        dist.push(next);
        power *= n;
    }

    let last = dist.last().unwrap();
    let room = &input[&b'T'];
    let boundary = room.recursive.len() * power - 1;
    let result = solve(last, power, &room.recursive);
    result.openings[&Left]
        .iter()
        .flat_map(|c| {
            result
                .dist
                .get(c)
                .iter()
                .flat_map(|m| {
                    m.iter()
                        .filter_map(|(other, d)| if other.1 == boundary { Some(*d) } else { None })
                })
                .collect::<Vec<_>>()
        })
        .min()
        .unwrap()
}

fn solve(last: &HashMap<u8, SubProblem>, power: usize, room: &[Vec<u8>]) -> SubProblem {
    let mut openings: HashMap<Edge, Vec<Coord>> = HashMap::new();
    let mut dist = HashMap::new();
    let boundary = power * room.len() - 1;

    openings.insert(
        Top,
        room[0]
            .iter()
            .enumerate()
            .flat_map(|(y, name)| {
                last[name].openings[&Top]
                    .iter()
                    .map(move |&(_, inner_y)| (0, y * power + inner_y))
            })
            .collect(),
    );

    openings.insert(
        Left,
        room.iter()
            .enumerate()
            .flat_map(|(x, row)| {
                let name = row[0];
                last[&name].openings[&Left]
                    .iter()
                    .map(move |&(inner_x, _)| (x * power + inner_x, 0))
            })
            .collect(),
    );

    openings.insert(
        Bottom,
        room.last()
            .unwrap()
            .iter()
            .enumerate()
            .flat_map(|(y, name)| {
                last[name].openings[&Bottom]
                    .iter()
                    .map(move |&(_, inner_y)| (boundary, y * power + inner_y))
            })
            .collect(),
    );

    openings.insert(
        Right,
        room.iter()
            .enumerate()
            .flat_map(|(x, row)| {
                let name = row.last().unwrap();
                last[name].openings[&Right]
                    .iter()
                    .map(move |&(inner_x, _)| (x * power + inner_x, boundary))
            })
            .collect(),
    );

    for (&_, cs) in openings.iter() {
        for &c in cs.iter() {
            let d = dijk(c, last, power, room);
            if !d.is_empty() {
                dist.insert(c, dijk(c, last, power, room));
            }
        }
    }

    openings = openings
        .into_iter()
        .map(|(e, m)| (e, m.into_iter().filter(|c| dist.contains_key(c)).collect()))
        .collect();

    SubProblem { openings, dist }
}

fn dijk(
    start: Coord,
    last: &HashMap<u8, SubProblem>,
    power: usize,
    room: &[Vec<u8>],
) -> HashMap<Coord, u64> {
    let mut dist = HashMap::new();
    dist.insert(start, 0);
    let mut queue = BinaryHeap::new();
    queue.push((Reverse(0), start));
    while let Some((Reverse(d), v)) = queue.pop() {
        if d > dist[&v] {
            continue;
        }
        let outer_coord = (v.0 / power, v.1 / power);
        let inner_coord = (v.0 % power, v.1 % power);
        let other = match inner_coord {
            (0, _) => v.0.checked_sub(1).map(|x| (x, v.1)),
            (_, 0) => v.1.checked_sub(1).map(|y| (v.0, y)),
            (_, y) if y == power - 1 => {
                if outer_coord.1 < room.len() - 1 {
                    Some((v.0, v.1 + 1))
                } else {
                    None
                }
            }
            (x, _) if x == power - 1 => {
                if outer_coord.0 < room.len() - 1 {
                    Some((v.0 + 1, v.1))
                } else {
                    None
                }
            }
            _ => panic!(),
        };
        if let Some(other) = other
            && dist.get(&other).is_none_or(|other_d| d + 1 < *other_d)
        {
            dist.insert(other, d + 1);
            queue.push((Reverse(d + 1), other));
        }

        if let Some(inner_dist) = last[&room[outer_coord.0][outer_coord.1]]
            .dist
            .get(&inner_coord)
        {
            for (other_inner, &inner_d) in inner_dist.iter() {
                let other = (
                    outer_coord.0 * power + other_inner.0,
                    outer_coord.1 * power + other_inner.1,
                );
                let new_d = d + inner_d;
                if dist.get(&other).is_none_or(|current_d| *current_d > new_d) {
                    dist.insert(other, new_d);
                    queue.push((Reverse(new_d), other));
                }
            }
        }
    }
    let boundary = room.len() * power - 1;
    dist.into_iter()
        .filter(|&((x, y), _)| x == 0 || y == 0 || x == boundary || y == boundary)
        .filter(|&(c, _)| c != start)
        .collect()
}

struct SubProblem {
    openings: HashMap<Edge, Vec<Coord>>,
    dist: HashMap<Coord, HashMap<Coord, u64>>,
}

fn build_mundane_dist(rooms: &Input) -> HashMap<u8, SubProblem> {
    let mut result = HashMap::new();
    for (&name, room) in rooms.iter() {
        let map = &room.mundane;
        let mut openings: HashMap<Edge, Vec<Coord>> = HashMap::new();
        openings.insert(
            Top,
            map[0]
                .iter()
                .enumerate()
                .filter_map(|(y, c)| if *c == Empty { Some((0, y)) } else { None })
                .collect(),
        );
        openings.insert(
            Left,
            map.iter()
                .enumerate()
                .filter_map(|(x, row)| if row[0] == Empty { Some((x, 0)) } else { None })
                .collect(),
        );
        openings.insert(
            Bottom,
            map.last()
                .unwrap()
                .iter()
                .enumerate()
                .filter_map(|(y, c)| {
                    if *c == Empty {
                        Some((map.len() - 1, y))
                    } else {
                        None
                    }
                })
                .collect(),
        );
        openings.insert(
            Right,
            map.iter()
                .enumerate()
                .filter_map(|(x, row)| {
                    if *row.last().unwrap() == Empty {
                        Some((x, row.len() - 1))
                    } else {
                        None
                    }
                })
                .collect(),
        );
        let dist: HashMap<(usize, usize), HashMap<(usize, usize), u64>> = openings
            .values()
            .flat_map(|cs| cs.iter())
            .map(|&o| (o, bfs(o, map)))
            .filter(|(_, map)| !map.is_empty())
            .collect();
        openings = openings
            .into_iter()
            .map(|(e, m)| (e, m.into_iter().filter(|c| dist.contains_key(c)).collect()))
            .collect();
        result.insert(name, SubProblem { openings, dist });
    }
    result
}

const DIRECTIONS: [(i64, i64); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn bfs(start: Coord, map: &[Vec<Space>]) -> HashMap<Coord, u64> {
    let mut queue = VecDeque::new();
    let mut dist = HashMap::new();
    dist.insert(start, 0);
    queue.push_back((start, 0));
    while let Some((c, d)) = queue.pop_front() {
        for direction in DIRECTIONS {
            let x = c.0 as i64 + direction.0;
            let y = c.1 as i64 + direction.1;
            if let Ok(x) = usize::try_from(x)
                && let Ok(y) = usize::try_from(y)
                && map
                    .get(x)
                    .and_then(|row| row.get(y))
                    .is_some_and(|s| *s == Empty)
                && !dist.contains_key(&(x, y))
            {
                dist.insert((x, y), d + 1);
                queue.push_back(((x, y), d + 1));
            }
        }
    }
    dist.into_iter()
        .filter(|(c, _)| c.0 == 0 || c.1 == 0 || c.0 == map.len() - 1 || c.1 == map.len() - 1)
        .filter(|&(c, _)| c != start)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::Space::{Empty, Wall};

    use super::*;
    use regex::Regex;
    use std::fs;
    use test_case::test_case;

    fn parse_input(input_str: &str) -> Input {
        let re_room = Regex::new(r#"Room "(.)""#).unwrap();
        let mut iter = input_str.lines();
        let mut result: HashMap<u8, Room> = HashMap::new();
        while let Some(line) = iter.next() {
            let cap = re_room.captures(line).unwrap();
            let name = cap[1].as_bytes()[0];
            iter.next();
            let mut recursive = Vec::new();
            while let Some(line) = iter.next()
                && !line.is_empty()
            {
                recursive.push(Vec::from(line.as_bytes()));
            }
            let mut mundane = Vec::new();
            while let Some(line) = iter.next()
                && !line.is_empty()
            {
                mundane.push(
                    line.as_bytes()
                        .iter()
                        .map(|b| match b {
                            b'#' => Wall,
                            b'.' => Empty,
                            _ => panic!(),
                        })
                        .collect(),
                );
            }
            result.insert(name, Room { recursive, mundane });
            iter.next();
        }
        result
    }

    #[test_case("input/sample", 19472200)]
    #[test_case("input/input", 856517188256424)]
    fn test_part_1(input_file: &str, expected: Output) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part1(input, 8), expected);
    }
}
