use std::collections::{HashMap, HashSet, VecDeque};

pub fn part1(graph: HashMap<u64, HashSet<u64>>) -> u64 {
    let corners: VecDeque<u64> = graph
        .iter()
        .filter_map(|(vertex, edges)| {
            if edges.len() == 2 {
                Some(*vertex)
            } else {
                None
            }
        })
        .collect();
    if corners.len() != 4 {
        panic!("Corners {:?}", corners);
    }

    let mut dist: HashMap<u64, u64> = corners.iter().map(|v| (*v, 0)).collect();
    let mut queue = corners;

    while let Some(vertex) = queue.pop_front() {
        let next_dist = dist[&vertex] + 1;
        for &next in graph[&vertex].iter() {
            if dist.contains_key(&next) {
                continue;
            }
            dist.insert(next, next_dist);
            queue.push_back(next);
        }
    }

    *dist.iter().max_by(|(_, d1), (_, d2)| d1.cmp(d2)).unwrap().0
}

pub fn part2(graph: HashMap<u64, HashSet<u64>>) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::{HashMap, HashSet},
        fs,
    };
    use test_case::test_case;

    fn parse_input(input_file: &str) -> HashMap<u64, HashSet<u64>> {
        let mut graph = HashMap::new();
        for line in input_file.lines() {
            let (left, right) = line.split_once('-').unwrap();
            let from = left.parse().unwrap();
            for to in right.split(',').map(|to_str| to_str.parse().unwrap()) {
                graph
                    .entry(from)
                    .and_modify(|edges: &mut HashSet<u64>| {
                        edges.insert(to);
                    })
                    .or_insert(HashSet::from([to]));
                graph
                    .entry(to)
                    .and_modify(|edges| {
                        edges.insert(from);
                    })
                    .or_insert(HashSet::from([from]));
            }
        }
        graph
    }

    #[test_case("input/sample0", 6)]
    #[test_case("input/input", 1315)]
    fn test_part_1(input_file: &str, expected: u64) {
        let input = parse_input(&fs::read_to_string(input_file).unwrap());
        assert_eq!(part1(input), expected);
    }

    #[test_case("input/sample0", 35332647)]
    #[test_case("input/input", 38115539)]
    fn test_part_2(input_file: &str, expected: u64) {
        let input = parse_input(&fs::read_to_string(input_file).unwrap());
        assert_eq!(part2(input), expected);
    }
}
