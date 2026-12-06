use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

use itertools::Itertools;

advent_of_code::solution!(6);

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct Coord(i64, i64);

#[derive(Debug)]
enum Transform {
    Identity,
    Rot90,
    Rot180,
    Rot270,
    FlipX,
    FlipY,
    Transpose,
    AntiTranspose,
}

impl Transform {
    const ALL: [Transform; 8] = [
        Transform::Identity,
        Transform::Rot90,
        Transform::Rot180,
        Transform::Rot270,
        Transform::FlipX,
        Transform::FlipY,
        Transform::Transpose,
        Transform::AntiTranspose,
    ];

    fn apply(&self, Coord(x, y): Coord) -> Coord {
        match self {
            Transform::Identity => Coord(x, y),
            Transform::Rot90 => Coord(-y, x),
            Transform::Rot180 => Coord(-x, -y),
            Transform::Rot270 => Coord(y, -x),
            Transform::FlipX => Coord(-x, y),
            Transform::FlipY => Coord(x, -y),
            Transform::Transpose => Coord(y, x),
            Transform::AntiTranspose => Coord(-y, -x),
        }
    }
}

impl std::ops::Add for Coord {
    type Output = Coord;
    fn add(self, rhs: Self) -> Self::Output {
        Coord(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl std::ops::Sub for Coord {
    type Output = Coord;
    fn sub(self, rhs: Self) -> Self::Output {
        Coord(self.0 - rhs.0, self.1 - rhs.1)
    }
}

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

fn parse_graph(input: &str) -> HashMap<u64, HashSet<u64>> {
    let mut graph = HashMap::<u64, HashSet<u64>>::new();
    for l in input.trim().lines() {
        let (node_id, neighbours) = parse_line(l).unwrap();
        for neighbours_id in neighbours {
            graph.entry(node_id).or_default().insert(neighbours_id);
            graph.entry(neighbours_id).or_default().insert(node_id);
        }
    }
    graph
}

fn bfs(graph: &HashMap<u64, HashSet<u64>>, start: u64) -> HashMap<u64, u64> {
    let mut queue = VecDeque::new();
    let mut dist_map = HashMap::new();
    queue.push_back((start, 0));
    dist_map.insert(start, 0);

    while let Some((node, dist)) = queue.pop_front() {
        for neighbour in &graph[&node] {
            if !dist_map.contains_key(neighbour) {
                dist_map.insert(*neighbour, dist + 1);
                queue.push_back((*neighbour, dist + 1));
            }
        }
    }
    dist_map
}

pub fn part_one(input: &str) -> Option<u64> {
    let graph = parse_graph(input);
    let nodes = graph.keys();

    let mut result = 0;
    let mut dist_min = u64::MAX;
    for starting_node in nodes {
        let dist_map = bfs(&graph, *starting_node);
        let total_dist = dist_map.values().sum();
        if total_dist < dist_min {
            dist_min = total_dist;
            result = *starting_node;
        }
    }

    Some(result)
}

fn solve_two(input: &str, starter_coords: (Coord, Coord, Coord), result_id: u64) -> Option<Coord> {
    let graph = parse_graph(input);

    // Look for corner
    let mut corner_id = 0;
    for (id, neighbours) in &graph {
        if neighbours.len() == 2 {
            corner_id = *id;
            break;
        }
    }

    let mut map = HashMap::new();
    map.insert(corner_id, Coord(0, 0));
    let mut rmap = HashMap::new();
    rmap.insert(Coord(0, 0), corner_id);

    let (dx, dy) = graph[&corner_id].iter().copied().collect_tuple()?;
    map.insert(dx, Coord(0, 1));
    map.insert(dy, Coord(1, 0));

    let mut queue = VecDeque::new();
    queue.push_back((dx, Coord(0, 1)));

    while let Some((node, dir)) = queue.pop_back() {
        for neigbour in &graph[&node] {
            if map.contains_key(neigbour) {
                continue;
            }
            let coord = map[&node] + dir;
            match graph[neigbour].len() {
                3 => {
                    if dir != Coord(0, 0) {
                        map.insert(*neigbour, coord);
                        rmap.insert(coord, *neigbour);
                        queue.push_back((*neigbour, dir));
                    }
                }
                2 => {
                    if dir != Coord(0, 0) {
                        map.insert(*neigbour, coord);
                        rmap.insert(coord, *neigbour);
                        let new_dir = Coord(dir.1, -dir.0);
                        queue.push_back((*neigbour, new_dir));
                    }
                }
                4 => {
                    // must have two known nodes !
                    let mut mapped_count = 0;
                    let mut neigh = Vec::new();
                    for nn in &graph[neigbour] {
                        if map.contains_key(nn) {
                            neigh.push(map[nn]);
                            mapped_count += 1;
                        }
                    }
                    if mapped_count > 1 {
                        let coord = if neigh[0].0 == neigh[1].0 {
                            Coord(neigh[0].0, (neigh[0].1 + neigh[1].1) / 2)
                        } else if neigh[0].1 == neigh[1].1 {
                            Coord((neigh[0].0 + neigh[1].0) / 2, neigh[0].1)
                        } else {
                            let a = Coord(neigh[0].0, neigh[1].1);
                            let b = Coord(neigh[1].0, neigh[0].1);
                            if rmap.contains_key(&a) { b } else { a }
                        };
                        map.insert(*neigbour, coord);
                        rmap.insert(coord, *neigbour);
                        queue.push_back((*neigbour, Coord(0, 0)));
                    }
                }

                _ => continue,
            }
        }
    }

    let ref_3_to_2 = starter_coords.2 - starter_coords.1;
    let ref_3_to_1 = starter_coords.2 - starter_coords.0;

    for t in &Transform::ALL {
        let cell_1 = t.apply(map[&1]);
        let cell_2 = t.apply(map[&2]);
        let cell_3 = t.apply(map[&3]);

        let delta_3_to_2 = cell_3 - cell_2;
        let delta_3_to_1 = cell_3 - cell_1;

        if delta_3_to_1 == ref_3_to_1 && delta_3_to_2 == ref_3_to_2 {
            let delta = starter_coords.0 - cell_1;
            return Some(t.apply(map[&result_id]) + delta);
        }
    }

    None
}

pub fn part_two(input: &str) -> Option<Coord> {
    solve_two(input, (Coord(47, 30), Coord(29, 59), Coord(56, 35)), 2026)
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
            7,
        );
        assert_eq!(result, Some(Coord(12, 22)));
    }
}
