use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs;

fn main() {
    let input = fs::read_to_string("2026/day-10/input.txt").expect("Input file could not be read");

    println!("Part 1: {}", solve_part1(&input));
    println!("Part 2: {}", solve_part2(&input));
}

fn parse_region(region: &str) -> (Vec<Vec<char>>, Vec<usize>, Vec<usize>) {
    let grid: Vec<Vec<char>> = region.lines().map(|line| line.chars().collect()).collect();

    let cols = grid[0].len();

    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            match ch {
                '@' => robots.push(r * cols + c),
                'S' => shelters.push(r * cols + c),
                _ => {}
            }
        }
    }

    (grid, robots, shelters)
}

fn bfs(grid: &[Vec<char>], start: usize, shelters: &[usize]) -> Vec<usize> {
    let rows = grid.len();
    let cols = grid[0].len();

    let mut dist = vec![usize::MAX; rows * cols];
    let mut queue = VecDeque::new();

    dist[start] = 0;
    queue.push_back(start);

    let directions = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];

    while let Some(pos) = queue.pop_front() {
        let r = pos / cols;
        let c = pos % cols;

        for (dr, dc) in directions {
            let nr = r as isize + dr;
            let nc = c as isize + dc;

            if nr < 0 || nc < 0 {
                continue;
            }

            let nr = nr as usize;
            let nc = nc as usize;

            if nr >= rows || nc >= cols {
                continue;
            }

            let next = nr * cols + nc;

            if grid[nr][nc] == '#' || dist[next] != usize::MAX {
                continue;
            }

            dist[next] = dist[pos] + 1;
            queue.push_back(next);
        }
    }

    shelters.iter().map(|&s| dist[s]).collect()
}

fn solve_region_part1(region: &str) -> u64 {
    let (grid, robots, shelters) = parse_region(region);
    let n = robots.len();

    assert_eq!(n, shelters.len());

    let costs: Vec<Vec<usize>> = robots
        .iter()
        .map(|&robot| bfs(&grid, robot, &shelters))
        .collect();

    let states = 1usize << n;
    let inf = u64::MAX / 2;

    let mut dp = vec![inf; states];
    dp[0] = 0;

    for mask in 0..states {
        let robot = mask.count_ones() as usize;

        if robot >= n || dp[mask] == inf {
            continue;
        }

        for shelter in 0..n {
            if mask & (1 << shelter) != 0 {
                continue;
            }

            let distance = costs[robot][shelter];

            if distance == usize::MAX {
                continue;
            }

            let next = mask | (1 << shelter);

            dp[next] = dp[next].min(dp[mask] + distance as u64);
        }
    }

    dp[states - 1]
}

fn heuristic(state: &[usize], distances: &[Vec<usize>]) -> u64 {
    let mut max_distance = 0usize;

    for &pos in state {
        let d = distances[pos].iter().copied().min().unwrap_or(usize::MAX);

        max_distance = max_distance.max(d);
    }

    if max_distance == usize::MAX {
        return 0;
    }

    max_distance as u64
}

fn solve_region_part2(region: &str) -> u64 {
    let (grid, mut robots, shelters) = parse_region(region);

    let rows = grid.len();
    let cols = grid[0].len();
    let cells = rows * cols;

    robots.sort_unstable();

    let mut walkable = vec![false; cells];

    for r in 0..rows {
        for c in 0..cols {
            walkable[r * cols + c] = grid[r][c] != '#';
        }
    }

    let mut shelter_map = vec![false; cells];

    for &s in &shelters {
        shelter_map[s] = true;
    }

    // precompute distances from every cell to every shelter
    let mut distances = vec![Vec::new(); cells];

    for pos in 0..cells {
        if !walkable[pos] {
            continue;
        }

        distances[pos] = bfs(&grid, pos, &shelters);
    }

    let directions = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];

    let start = robots;

    let mut heap = BinaryHeap::new();
    let mut best: HashMap<Vec<usize>, u64> = HashMap::new();

    let h = heuristic(&start, &distances);

    heap.push(Reverse((h, 0u64, start.clone())));
    best.insert(start, 0);

    let mut processed = 0usize;

    while let Some(Reverse((_, cost, state))) = heap.pop() {
        if best.get(&state) != Some(&cost) {
            continue;
        }

        if state.iter().all(|&p| shelter_map[p]) {
            return cost;
        }

        processed += 1;

        if processed % 100_000 == 0 {
            eprintln!(
                "Processed: {} | States: {} | Cost: {}",
                processed,
                best.len(),
                cost
            );
        }

        for (dr, dc) in directions {
            let mut destinations = Vec::with_capacity(state.len());

            for &pos in &state {
                let r = pos / cols;
                let c = pos % cols;

                let nr = r as isize + dr;
                let nc = c as isize + dc;

                if nr < 0 || nc < 0 {
                    destinations.push(pos);
                    continue;
                }

                let nr = nr as usize;
                let nc = nc as usize;

                if nr >= rows || nc >= cols {
                    destinations.push(pos);
                    continue;
                }

                let target = nr * cols + nc;

                if walkable[target] {
                    destinations.push(target);
                } else {
                    destinations.push(pos);
                }
            }

            let mut moved: Vec<bool> = destinations
                .iter()
                .zip(&state)
                .map(|(&a, &b)| a != b)
                .collect();

            loop {
                let mut changed = false;

                for i in 0..state.len() {
                    if !moved[i] {
                        continue;
                    }

                    for j in 0..state.len() {
                        if i != j && destinations[i] == state[j] && !moved[j] {
                            moved[i] = false;
                            changed = true;
                            break;
                        }
                    }
                }

                if !changed {
                    break;
                }
            }

            let mut next = Vec::with_capacity(state.len());

            for i in 0..state.len() {
                if moved[i] {
                    next.push(destinations[i]);
                } else {
                    next.push(state[i]);
                }
            }

            next.sort_unstable();

            if next.windows(2).any(|w| w[0] == w[1]) {
                continue;
            }

            let next_cost = cost + 1;

            if best.get(&next).is_some_and(|&old| old <= next_cost) {
                continue;
            }

            best.insert(next.clone(), next_cost);

            let h = heuristic(&next, &distances);

            heap.push(Reverse((next_cost + h, next_cost, next)));
        }
    }

    panic!("No solution found");
}

fn solve_part1(input: &str) -> u64 {
    input.trim().split("\n\n").map(solve_region_part1).product()
}

fn solve_part2(input: &str) -> u64 {
    input
        .trim()
        .split("\n\n")
        .enumerate()
        .map(|(i, region)| {
            eprintln!("Solving Part 2 region {}", i + 1);
            solve_region_part2(region)
        })
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_part1() {
        assert_eq!(solve_part1(EXAMPLE), 48384);
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            solve_region_part2(EXAMPLE.split("\n\n").next().unwrap()),
            21
        );

        assert_eq!(solve_part2(EXAMPLE), 11424);
    }
}
