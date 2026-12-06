use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

advent_of_code::solution!(6);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Coord(u64, u64);

impl Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

fn parse_line(input: &str) -> Option<(u64, Vec<u64>)> {
    let (node, neighbours) = input.trim().split_once("-").unwrap();
    let node = node.parse::<u64>().unwrap();
    let neighbours: Vec<u64> = neighbours.split(',').map(|s| s.parse().unwrap()).collect();
    Some((node, neighbours))
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut graph = HashMap::<u64, HashSet<u64>>::new();
    for l in input.trim().lines() {
        let (node_id, neighbours) = parse_line(l).unwrap();
        for neighbours_id in neighbours {
            graph.entry(node_id).or_default().insert(neighbours_id);
            graph.entry(neighbours_id).or_default().insert(node_id);
        }
    }

    let nodes = graph.keys();

    let mut result = 0;
    let mut dist_min = u64::MAX;
    for starting_node in nodes {
        let mut queue = VecDeque::new();
        let mut dist_map = HashMap::new();
        queue.push_back((starting_node, 0));
        dist_map.insert(starting_node, 0);

        while let Some((node, dist)) = queue.pop_front() {
            for neighbour in &graph[node] {
                if !dist_map.contains_key(neighbour) {
                    dist_map.insert(neighbour, dist + 1);
                    queue.push_back((neighbour, dist + 1));
                }
            }
        }

        let total_dist = dist_map.values().sum();
        if total_dist < dist_min {
            dist_min = total_dist;
            result = *starting_node;
        }
    }

    Some(result)
}

fn solve_two(input: &str, starter_coords: (Coord, Coord, Coord)) -> Option<Coord> {
    None
}

pub fn part_two(input: &str) -> Option<Coord> {
    solve_two(input, (Coord(47, 30), Coord(29, 59), Coord(56, 35)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_line() {
        assert_eq!(parse_line("7-8"), Some((7, vec![8])));
        assert_eq!(parse_line("6-9,8"), Some((6, vec![9, 8])));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = solve_two(
            &advent_of_code::template::read_file("examples", DAY),
            (Coord(11, 20), Coord(10, 22), Coord(12, 20)),
        );
        assert_eq!(result, Some(Coord(12, 22)));
    }
}
