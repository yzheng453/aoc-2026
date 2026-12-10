use std::collections::{HashMap, VecDeque};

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

            robots
                .map(|robot| {
                    let mut queue = VecDeque::new();
                    queue.push_back(robot);
                    let mut dist: HashMap<(usize, usize), u64> = HashMap::new();
                    dist.insert(robot, 0);
                    while let Some(position) = queue.pop_front() {
                        let current_d = dist[&position];
                        for direction in DIRECTIONS {
                            if let Ok(x) = usize::try_from(position.0 as i64 + direction.0)
                                && let Ok(y) = usize::try_from(position.1 as i64 + direction.1)
                                && let Some(tile) = region.map.get(x).and_then(|row| row.get(y))
                            {
                                match tile {
                                    Tile::Path => {
                                        dist.entry((x, y)).or_insert_with(|| {
                                            queue.push_back((x, y));
                                            current_d + 1
                                        });
                                    }
                                    Tile::Crystal | Tile::Robot => {}
                                    Tile::Shelter => {
                                        return current_d + 1;
                                    }
                                }
                            }
                        }
                    }
                    panic!()
                })
                .sum::<u64>()
        })
        .product()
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

            let mut queue = VecDeque::new();
            queue.push_back(robots.clone());
            let mut dist: HashMap<_, u64> = HashMap::new();
            dist.insert(robots, 0);
            while let Some(positions) = queue.pop_front() {
                let current_d = dist[&positions];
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
                        return current_d + 1;
                    }
                    dist.entry(new_positions.clone()).or_insert_with(|| {
                        queue.push_back(new_positions);
                        current_d + 1
                    });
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

    fn parse_input<'a>(input_file: &'a str) -> Input {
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
    #[test_case("input/input", 0)]
    fn test_part_2(input_file: &str, expected: Output) {
        let input_str = fs::read_to_string(input_file).unwrap();
        let input = parse_input(&input_str);
        assert_eq!(part2(input), expected);
    }
}
