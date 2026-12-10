use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, VecDeque},
};

pub type Input = Vec<Region>;
pub type Output = u64;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Path,
    Crystal,
    Shelter,
    Robot,
}

pub struct Region {
    map: Vec<Vec<Tile>>,
}

const DIRECTIONS: [(i64, i64); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

pub fn part1(input: Input) -> Output {
    input
        .iter()
        .map(|region| {
            let robots = region.map.iter().enumerate().flat_map(|(x, row)| {
                row.iter().enumerate().filter_map(move |(y, tile)| {
                    if *tile == Tile::Robot {
                        Some((x, y))
                    } else {
                        None
                    }
                })
            });

            let dist = dist_from_shelter(&region.map);

            robots.map(|robot| dist[&robot]).sum::<u64>()
        })
        .product()
}

fn dist_from_shelter(map: &[Vec<Tile>]) -> HashMap<(usize, usize), u64> {
    let shelters: VecDeque<_> = map
        .iter()
        .enumerate()
        .flat_map(|(x, row)| {
            row.iter().enumerate().filter_map(move |(y, tile)| {
                if *tile == Tile::Shelter {
                    Some((x, y))
                } else {
                    None
                }
            })
        })
        .collect();
    let mut dist: HashMap<(usize, usize), u64> = HashMap::new();
    shelters.iter().for_each(|shelter| {
        dist.insert(*shelter, 0);
    });
    let mut queue = shelters;
    while let Some(position) = queue.pop_front() {
        let current_d = dist[&position];
        for direction in DIRECTIONS {
            if let Ok(x) = usize::try_from(position.0 as i64 + direction.0)
                && let Ok(y) = usize::try_from(position.1 as i64 + direction.1)
                && let Some(tile) = map.get(x).and_then(|row| row.get(y))
            {
                match tile {
                    Tile::Path | Tile::Robot | Tile::Shelter => {
                        dist.entry((x, y)).or_insert_with(|| {
                            queue.push_back((x, y));
                            current_d + 1
                        });
                    }
                    Tile::Crystal => {}
                }
            }
        }
    }
    dist
}

#[derive(PartialEq, Eq)]
struct State {
    f_score: u64,
    positions: Vec<(usize, usize)>,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_score
            .cmp(&self.f_score)
            .then(self.positions.cmp(&other.positions))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn part2(input: Input) -> Output {
    input
        .iter()
        .map(|region| {
            let robots: Vec<_> = region
                .map
                .iter()
                .enumerate()
                .flat_map(|(x, row)| {
                    row.iter().enumerate().filter_map(move |(y, tile)| {
                        if *tile == Tile::Robot {
                            Some((x, y))
                        } else {
                            None
                        }
                    })
                })
                .collect();

            let dist_s = dist_from_shelter(&region.map);

            let mut queue = BinaryHeap::new();
            queue.push(State {
                f_score: robots.iter().map(|p| dist_s[p]).max().unwrap(),
                positions: robots.clone(),
            });
            let mut dist: HashMap<_, (u64, Vec<(usize, usize)>)> = HashMap::new();
            dist.insert(robots, (0, Vec::new()));
            while let Some(state) = queue.pop() {
                let positions = state.positions;
                let (current_d, _) = dist[&positions];

                for direction in DIRECTIONS {
                    let new_positions: Vec<_> = positions
                        .iter()
                        .map(|&position| {
                            if let Ok(x) = usize::try_from(position.0 as i64 + direction.0)
                                && let Ok(y) = usize::try_from(position.1 as i64 + direction.1)
                                && let Some(tile) = region.map.get(x).and_then(|row| row.get(y))
                            {
                                match tile {
                                    Tile::Path | Tile::Robot | Tile::Shelter => (x, y),
                                    Tile::Crystal => position,
                                }
                            } else {
                                position
                            }
                        })
                        .collect();

                    if new_positions
                        .iter()
                        .all(|position| region.map[position.0][position.1] == Tile::Shelter)
                    {
                        println!("{}", current_d + 1);
                        let mut ps = &positions;
                        while !ps.is_empty() {
                            println!(
                                "d {:?}, {:?}",
                                ps.iter().map(|p| dist_s[p]).collect::<Vec<u64>>(),
                                ps
                            );
                            ps = &dist[ps].1;
                        }
                        return current_d + 1;
                    }

                    if dist
                        .get(&new_positions)
                        .is_none_or(|(d, _)| *d > current_d + 1)
                    {
                        let new_max_d = new_positions.iter().map(|p| dist_s[p]).max().unwrap();
                        dist.insert(new_positions.clone(), (current_d + 1, positions.clone()));
                        queue.push(State {
                            f_score: current_d + 1 + new_max_d,
                            positions: new_positions,
                        });
                    }
                }
            }
            panic!()
        })
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use test_case::test_case;

    fn parse_input(input_file: &str) -> Input {
        let (mut regions, map) =
            input_file
                .lines()
                .fold((Vec::new(), Vec::new()), |(mut regions, mut map), line| {
                    if line.is_empty() {
                        regions.push(Region { map });
                        (regions, Vec::new())
                    } else {
                        let row = line
                            .chars()
                            .map(|c| match c {
                                '#' => Tile::Crystal,
                                '.' => Tile::Path,
                                '@' => Tile::Robot,
                                'S' => Tile::Shelter,
                                _ => panic!(),
                            })
                            .collect();
                        map.push(row);
                        (regions, map)
                    }
                });
        regions.push(Region { map });
        regions
    }

    #[test_case("input/sample", 48384)]
    #[test_case("input/input", 53973319680)]
    fn test_part_1(input_file: &str, expected: Output) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part1(input), expected);
    }

    #[test_case("input/sample", 11424)]
    #[test_case("input/input", 1120801500)]
    fn test_part_2(input_file: &str, expected: Output) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part2(input), expected);
    }
}
