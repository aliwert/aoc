use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

type Graph = HashMap<u64, Vec<u64>>;
type Point = (i64, i64);

fn parse_graph(input: &str) -> Graph {
    let mut graph: HashMap<u64, HashSet<u64>> = HashMap::new();

    for line in input.lines() {
        let Some((id, connections)) = line.trim().split_once('-') else {
            continue;
        };

        let id: u64 = id.parse().unwrap();

        graph.entry(id).or_default();

        for connection in connections.split(',') {
            let neighbor: u64 = connection.trim().parse().unwrap();

            graph.entry(id).or_default().insert(neighbor);
            graph.entry(neighbor).or_default().insert(id);
        }
    }

    graph
        .into_iter()
        .map(|(id, neighbors)| (id, neighbors.into_iter().collect()))
        .collect()
}

fn bfs(graph: &Graph, start: u64) -> HashMap<u64, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start, 0);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        let distance = distances[&current];

        for &neighbor in &graph[&current] {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, distance + 1);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn find_corners(graph: &Graph) -> Vec<u64> {
    graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .collect()
}

fn solve_part1(graph: &Graph) -> u64 {
    let corners = find_corners(graph);

    assert_eq!(corners.len(), 4);

    // calculate distances from all four corners
    let distances: Vec<HashMap<u64, usize>> =
        corners.iter().map(|&corner| bfs(graph, corner)).collect();

    // find the node equally distant from all four corners
    for &id in graph.keys() {
        let mut values = distances.iter().map(|distance| distance[&id]);

        let first = values.next().unwrap();

        if values.all(|distance| distance == first) {
            return id;
        }
    }

    panic!("center node not found");
}

fn transform(p: Point, swap: bool, sx: i64, sy: i64) -> Point {
    let (x, y) = if swap { (p.1, p.0) } else { p };

    (x * sx, y * sy)
}

fn solve_part2(graph: &Graph) -> Point {
    let corners = find_corners(graph);

    assert_eq!(corners.len(), 4);

    // calculate grid dimensions
    let size = (graph.len() as f64).sqrt() as usize;

    assert_eq!(size * size, graph.len());

    let side = (size - 1) as i64;

    // select three corners
    let c0 = corners[0];
    let d0 = bfs(graph, c0);

    let adjacent: Vec<u64> = corners
        .iter()
        .copied()
        .filter(|&c| c != c0 && d0[&c] == side as usize)
        .collect();

    assert_eq!(adjacent.len(), 2);

    let c1 = adjacent[0];
    let c2 = adjacent[1];

    // calculate distances from three corners
    let d0 = bfs(graph, c0);
    let d1 = bfs(graph, c1);
    let d2 = bfs(graph, c2);

    // calculate intrinsic grid coordinates
    let mut positions: HashMap<u64, Point> = HashMap::new();

    for &id in graph.keys() {
        let a = d0[&id] as i64;
        let b = d1[&id] as i64;
        let c = d2[&id] as i64;

        let x = (a - b + side) / 2;
        let y = (a - c + side) / 2;

        positions.insert(id, (x, y));
    }

    // define known coordinates
    let targets = [
        (1u64, (47i64, 30i64)),
        (2u64, (29i64, 59i64)),
        (3u64, (56i64, 35i64)),
    ];

    // try all rotations and reflections
    for swap in [false, true] {
        for sx in [-1i64, 1] {
            for sy in [-1i64, 1] {
                let p1 = transform(positions[&1], swap, sx, sy);
                let p2 = transform(positions[&2], swap, sx, sy);
                let p3 = transform(positions[&3], swap, sx, sy);

                // align the first reference point
                let dx = targets[0].1.0 - p1.0;
                let dy = targets[0].1.1 - p1.1;

                let matches = (p2.0 + dx, p2.1 + dy) == targets[1].1
                    && (p3.0 + dx, p3.1 + dy) == targets[2].1;

                if matches {
                    // calculate coordinates of light 2026
                    let (x, y) = positions[&2026];

                    let result = transform((x, y), swap, sx, sy);

                    return (result.0 + dx, result.1 + dy);
                }
            }
        }
    }

    panic!("grid orientation not found");
}

fn main() {
    let input = fs::read_to_string("2026/day-06/input.txt").expect("input file could not be read");

    let graph = parse_graph(&input);

    println!("Part 1: {}", solve_part1(&graph));

    let (x, y) = solve_part2(&graph);

    println!("Part 2: {},{}", x, y);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3";

    #[test]
    fn test_part1_example() {
        let graph = parse_graph(EXAMPLE);

        assert_eq!(solve_part1(&graph), 6);
    }
}
