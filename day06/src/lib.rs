use std::collections::{HashMap, HashSet, VecDeque};

pub fn part1(graph: HashMap<i64, HashSet<i64>>) -> i64 {
    let corners = find_corners(&graph);

    let dist = dist_from(corners, &graph);
    *dist.iter().max_by(|(_, d1), (_, d2)| d1.cmp(d2)).unwrap().0
}

pub fn part2(graph: HashMap<i64, HashSet<i64>>) -> (i64, i64) {
    let corners = find_corners(&graph);
    let corner = corners[0];
    let mut iter = graph[&corner].iter();
    let axis0 = build_axis(corner, *iter.next().unwrap(), &graph);
    let axis1 = build_axis(corner, *iter.next().unwrap(), &graph);
    let dist0 = dist_from(axis0, &graph);
    let dist1 = dist_from(axis1, &graph);

    let d0 = dist0[&1] - dist0[&2];
    let d1 = dist1[&1] - dist1[&2];
    let x2026 = if d0 == 18 {
        dist0[&2026] - dist0[&1] + 47
    } else if d0 == -18 {
        47 - dist0[&2026] + dist0[&1]
    } else if d1 == 18 {
        dist1[&2026] - dist1[&1] + 47
    } else if d1 == -18 {
        47 - dist1[&2026] + dist1[&1]
    } else {
        panic!()
    };

    let y2026 = if d0 == -29 {
        dist0[&2026] - dist0[&1] + 30
    } else if d0 == 29 {
        30 - dist0[&2026] + dist0[&1]
    } else if d1 == -29 {
        dist1[&2026] - dist1[&1] + 30
    } else if d1 == 29 {
        30 - dist1[&2026] + dist1[&1]
    } else {
        panic!()
    };

    (x2026, y2026)
}

fn build_axis(corner: i64, first: i64, graph: &HashMap<i64, HashSet<i64>>) -> VecDeque<i64> {
    let mut axis = VecDeque::from([corner]);
    let mut last = corner;
    let mut current = Some(first);
    while let Some(vertex) = current {
        axis.push_back(vertex);
        let connected = &graph[&vertex];
        if connected.len() == 2 {
            current = None;
        } else {
            let next = *connected
                .iter()
                .filter(|&v| *v != last)
                .find(|&v| graph[v].len() < 4)
                .unwrap();
            last = vertex;
            current = Some(next)
        }
    }
    axis
}

fn find_corners(graph: &HashMap<i64, HashSet<i64>>) -> VecDeque<i64> {
    let corners: VecDeque<i64> = graph
        .iter()
        .filter_map(|(vertex, edges)| {
            if edges.len() == 2 {
                Some(*vertex)
            } else {
                None
            }
        })
        .collect();
    corners
}

fn dist_from(
    starting_points: VecDeque<i64>,
    graph: &HashMap<i64, HashSet<i64>>,
) -> HashMap<i64, i64> {
    let mut dist: HashMap<i64, i64> = starting_points.iter().map(|v| (*v, 0)).collect();
    let mut queue = starting_points;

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
    dist
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::{HashMap, HashSet},
        fs,
    };
    use test_case::test_case;

    fn parse_input(input_file: &str) -> HashMap<i64, HashSet<i64>> {
        let mut graph = HashMap::new();
        for line in input_file.lines() {
            let (left, right) = line.split_once('-').unwrap();
            let from = left.parse().unwrap();
            for to in right.split(',').map(|to_str| to_str.parse().unwrap()) {
                graph
                    .entry(from)
                    .and_modify(|edges: &mut HashSet<i64>| {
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
    fn test_part_1(input_file: &str, expected: i64) {
        let input = parse_input(&fs::read_to_string(input_file).unwrap());
        assert_eq!(part1(input), expected);
    }

    #[test_case("input/input", (33, 51))]
    fn test_part_2(input_file: &str, expected: (i64, i64)) {
        let input = parse_input(&fs::read_to_string(input_file).unwrap());
        assert_eq!(part2(input), expected);
    }
}
