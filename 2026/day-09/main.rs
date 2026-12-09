use std::fs;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Empty,
    Obstacle,
    Vertical,
    Horizontal,
    F,
    Seven,
    L,
    J,
}

impl Tile {
    fn connections(&self) -> [bool; 4] {
        match self {
            Tile::Vertical => [true, true, false, false],
            Tile::Horizontal => [false, false, true, true],
            Tile::F => [false, true, false, true],
            Tile::Seven => [false, true, true, false],
            Tile::L => [true, false, false, true],
            Tile::J => [true, false, true, false],
            _ => [false; 4],
        }
    }

    fn cost(&self) -> u128 {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::F => 5,
            Tile::Seven => 7,
            Tile::L => 11,
            Tile::J => 13,
            _ => 0,
        }
    }
}

const SHAPES: [Tile; 6] = [
    Tile::Vertical,
    Tile::Horizontal,
    Tile::F,
    Tile::Seven,
    Tile::L,
    Tile::J,
];

const DIRECTIONS: [(isize, isize, usize, usize); 4] =
    [(-1, 0, 0, 1), (1, 0, 1, 0), (0, -1, 2, 3), (0, 1, 3, 2)];

fn parse_tile(c: char) -> Tile {
    match c {
        '.' => Tile::Empty,
        '#' => Tile::Obstacle,
        '|' => Tile::Vertical,
        '-' => Tile::Horizontal,
        'F' => Tile::F,
        '7' => Tile::Seven,
        'L' => Tile::L,
        'J' => Tile::J,
        _ => panic!("Unknown tile: {}", c),
    }
}

fn parse_grid(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .map(|line| line.chars().map(parse_tile).collect())
        .collect()
}

fn can_be_tile(grid: &[Vec<Tile>], row: usize, col: usize, candidate: Tile) -> bool {
    let height = grid.len() as isize;
    let width = grid[0].len() as isize;

    let connections = candidate.connections();

    for &(dr, dc, direction, opposite) in &DIRECTIONS {
        let nr = row as isize + dr;
        let nc = col as isize + dc;

        let connected = connections[direction];

        if nr < 0 || nr >= height || nc < 0 || nc >= width {
            if connected {
                return false;
            }
            continue;
        }

        let neighbor = grid[nr as usize][nc as usize];

        match neighbor {
            Tile::Obstacle => {
                if connected {
                    return false;
                }
            }

            Tile::Empty => {}

            known => {
                let neighbor_connections = known.connections();

                if connected != neighbor_connections[opposite] {
                    return false;
                }
            }
        }
    }

    true
}

fn deduce_tile(grid: &[Vec<Tile>], row: usize, col: usize) -> Option<Tile> {
    let mut candidate = None;
    let mut count = 0;

    for &shape in &SHAPES {
        if can_be_tile(grid, row, col, shape) {
            candidate = Some(shape);
            count += 1;
        }
    }

    if count == 1 { candidate } else { None }
}

fn solve_part1_grid(grid: &mut Vec<Vec<Tile>>) {
    loop {
        let mut updates = Vec::new();

        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                if grid[row][col] != Tile::Empty {
                    continue;
                }

                if let Some(tile) = deduce_tile(grid, row, col) {
                    updates.push((row, col, tile));
                }
            }
        }

        if updates.is_empty() {
            break;
        }

        for (row, col, tile) in updates {
            grid[row][col] = tile;
        }
    }
}

fn calculate_part1_cost(grid: &[Vec<Tile>]) -> u128 {
    let mut total = 0u128;

    for (row, line) in grid.iter().enumerate() {
        for (col, tile) in line.iter().enumerate() {
            let position_factor = 1 + row as u128 + 1000 * col as u128;

            total += tile.cost() * position_factor;
        }
    }

    total
}

fn solve_part1(input: &str) -> u128 {
    let mut grid = parse_grid(input);

    solve_part1_grid(&mut grid);

    calculate_part1_cost(&grid)
}

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

const SHAPE_BITS: [u8; 6] = [
    UP | DOWN,
    LEFT | RIGHT,
    DOWN | RIGHT,
    DOWN | LEFT,
    UP | RIGHT,
    UP | LEFT,
];

const ALL: u8 = (1 << 6) - 1;

const DIRS: [(isize, isize, u8, u8); 4] = [
    (-1, 0, UP, DOWN),
    (1, 0, DOWN, UP),
    (0, -1, LEFT, RIGHT),
    (0, 1, RIGHT, LEFT),
];

fn parse_domain(c: char) -> u8 {
    match c {
        '.' => ALL,
        '#' => 0,
        '|' => 1 << 0,
        '-' => 1 << 1,
        'F' => 1 << 2,
        '7' => 1 << 3,
        'L' => 1 << 4,
        'J' => 1 << 5,
        _ => panic!("Unknown tile: {}", c),
    }
}

fn parse_domains(input: &str) -> (usize, usize, Vec<u8>) {
    let rows: Vec<&str> = input.lines().collect();

    let height = rows.len();
    let width = rows[0].len();

    let domains = rows
        .iter()
        .flat_map(|line| line.chars().map(parse_domain))
        .collect();

    (height, width, domains)
}

fn build_neighbors(height: usize, width: usize) -> Vec<[Option<usize>; 4]> {
    let mut neighbors = vec![[None; 4]; height * width];

    for row in 0..height {
        for col in 0..width {
            let index = row * width + col;

            for (d, &(dr, dc, _, _)) in DIRS.iter().enumerate() {
                let nr = row as isize + dr;
                let nc = col as isize + dc;

                if nr >= 0 && nr < height as isize && nc >= 0 && nc < width as isize {
                    neighbors[index][d] = Some(nr as usize * width + nc as usize);
                }
            }
        }
    }

    neighbors
}

fn has_connection(shape: u8, direction: u8) -> bool {
    shape & direction != 0
}

fn compatible(domains: &[u8], neighbors: &[[Option<usize>; 4]], index: usize, shape: u8) -> bool {
    for (d, &(_, _, direction, opposite)) in DIRS.iter().enumerate() {
        let connected = has_connection(shape, direction);

        match neighbors[index][d] {
            None => {
                if connected {
                    return false;
                }
            }

            Some(next) => {
                let next_domain = domains[next];

                if next_domain == 0 {
                    if connected {
                        return false;
                    }

                    continue;
                }

                let mut supported = false;

                for (candidate_index, &candidate) in SHAPE_BITS.iter().enumerate() {
                    if next_domain & (1 << candidate_index) == 0 {
                        continue;
                    }

                    if has_connection(candidate, opposite) == connected {
                        supported = true;
                        break;
                    }
                }

                if !supported {
                    return false;
                }
            }
        }
    }

    true
}

fn has_closed_subcycle(domains: &[u8], neighbors: &[[Option<usize>; 4]]) -> bool {
    let n = domains.len();

    let mut forced = vec![Vec::<usize>::new(); n];

    for index in 0..n {
        if domains[index] == 0 {
            continue;
        }

        for (d, &(_, _, direction, _)) in DIRS.iter().enumerate() {
            let mut all_connected = true;

            for (candidate_index, &shape) in SHAPE_BITS.iter().enumerate() {
                if domains[index] & (1 << candidate_index) != 0 && !has_connection(shape, direction)
                {
                    all_connected = false;
                    break;
                }
            }

            if all_connected {
                if let Some(next) = neighbors[index][d] {
                    if domains[next] != 0 {
                        forced[index].push(next);
                    }
                }
            }
        }
    }

    let total = domains.iter().filter(|&&d| d != 0).count();
    let mut visited = vec![false; n];

    for start in 0..n {
        if domains[start] == 0 || visited[start] {
            continue;
        }

        let mut stack = vec![start];
        let mut component = Vec::new();

        visited[start] = true;

        while let Some(current) = stack.pop() {
            component.push(current);

            for &next in &forced[current] {
                if !visited[next] {
                    visited[next] = true;
                    stack.push(next);
                }
            }
        }

        let closed = component.iter().all(|&index| forced[index].len() == 2);

        if closed && component.len() < total {
            return true;
        }
    }

    false
}

fn propagate(domains: &mut Vec<u8>, neighbors: &[[Option<usize>; 4]]) -> bool {
    loop {
        let mut changed = false;

        for index in 0..domains.len() {
            if domains[index] == 0 {
                continue;
            }

            let old_domain = domains[index];
            let mut new_domain = 0u8;

            for (candidate_index, &shape) in SHAPE_BITS.iter().enumerate() {
                let bit = 1 << candidate_index;

                if old_domain & bit == 0 {
                    continue;
                }

                if compatible(domains, neighbors, index, shape) {
                    new_domain |= bit;
                }
            }

            if new_domain == 0 {
                return false;
            }

            if new_domain != old_domain {
                domains[index] = new_domain;
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    !has_closed_subcycle(domains, neighbors)
}

fn is_single_loop(domains: &[u8], neighbors: &[[Option<usize>; 4]]) -> bool {
    let start = match domains.iter().position(|&d| d != 0) {
        Some(index) => index,
        None => return false,
    };

    let mut visited = vec![false; domains.len()];
    let mut stack = vec![start];

    visited[start] = true;

    while let Some(index) = stack.pop() {
        let shape_index = domains[index].trailing_zeros() as usize;
        let shape = SHAPE_BITS[shape_index];

        for (d, &(_, _, direction, _)) in DIRS.iter().enumerate() {
            if !has_connection(shape, direction) {
                continue;
            }

            let next = match neighbors[index][d] {
                Some(next) => next,
                None => return false,
            };

            if domains[next] == 0 {
                return false;
            }

            if !visited[next] {
                visited[next] = true;
                stack.push(next);
            }
        }
    }

    domains
        .iter()
        .enumerate()
        .all(|(i, &domain)| domain == 0 || visited[i])
}

fn search(mut domains: Vec<u8>, neighbors: &[[Option<usize>; 4]]) -> Option<Vec<u8>> {
    if !propagate(&mut domains, neighbors) {
        return None;
    }

    let mut best_index = None;
    let mut best_count = u32::MAX;

    for (index, &domain) in domains.iter().enumerate() {
        if domain == 0 {
            continue;
        }

        let count = domain.count_ones();

        if count > 1 && count < best_count {
            best_count = count;
            best_index = Some(index);
        }
    }

    let index = match best_index {
        Some(index) => index,

        None => {
            return if is_single_loop(&domains, neighbors) {
                Some(domains)
            } else {
                None
            };
        }
    };

    let domain = domains[index];

    for candidate_index in 0..6 {
        let bit = 1 << candidate_index;

        if domain & bit == 0 {
            continue;
        }

        let mut next_domains = domains.clone();
        next_domains[index] = bit;

        if let Some(solution) = search(next_domains, neighbors) {
            return Some(solution);
        }
    }

    None
}

fn calculate_part2_cost(domains: &[u8], height: usize, width: usize) -> u128 {
    let costs = [2u128, 3, 5, 7, 11, 13];

    let mut total = 0u128;

    for row in 0..height {
        for col in 0..width {
            let index = row * width + col;
            let domain = domains[index];

            if domain == 0 {
                continue;
            }

            let shape_index = domain.trailing_zeros() as usize;

            let position_factor = 1 + row as u128 + 1000 * col as u128;

            total += costs[shape_index] * position_factor;
        }
    }

    total
}

fn solve_part2(input: &str) -> u128 {
    let (height, width, domains) = parse_domains(input);

    let neighbors = build_neighbors(height, width);

    let solution = search(domains, &neighbors).expect("No valid single-loop solution found");

    calculate_part2_cost(&solution, height, width)
}

fn main() {
    let input = fs::read_to_string("2026/day-09/input.txt").expect("Failed to read input");

    let part1 = solve_part1(&input);
    let part2 = solve_part2(&input);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_small_example() {
        let input = "\
        F-7
        |#|
        L-J";

        assert_eq!(solve_part1(input), 50104);
    }

    #[test]
    fn test_part1_example() {
        let input = "\
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..";

        assert_eq!(solve_part1(input), 290521);
    }

    #[test]
    fn test_part2_small_example() {
        let input = "\
            F-7
            |#|
            L-J";

        assert_eq!(solve_part2(input), 50104);
    }

    #[test]
    fn test_part2_example() {
        let input = "\
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..";

        assert_eq!(solve_part2(input), 662985);
    }
}
