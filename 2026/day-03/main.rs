use std::collections::HashSet;
use std::fs;

fn main() {
    let input = fs::read_to_string("2026/day-03/input.txt").expect("Input file could not be read");

    println!("Part 1: {}", solve_part1(&input));
    println!("Part 2: {}", solve_part2(&input));
}

// Part 1: Grid-aligned squares
fn solve_part1(input: &str) -> u64 {
    let grid: Vec<Vec<u8>> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().as_bytes().to_vec())
        .collect();

    if grid.is_empty() {
        return 0;
    }

    let rows = grid.len();
    let cols = grid[0].len();

    let mut total = 0;

    for r1 in 0..rows {
        for c1 in 0..cols {
            for size in 1..(rows - r1).min(cols - c1) {
                let r2 = r1 + size;
                let c2 = c1 + size;

                if grid[r1][c1] == b'#'
                    && grid[r1][c2] == b'#'
                    && grid[r2][c1] == b'#'
                    && grid[r2][c2] == b'#'
                {
                    total += 1;
                }
            }
        }
    }

    total
}

// Part 2: Squares at any rotation
fn solve_part2(input: &str) -> u64 {
    let mut trees: Vec<(i32, i32)> = Vec::new();

    // Store all tree coordinates
    for (row, line) in input.lines().enumerate() {
        for (col, cell) in line.trim().chars().enumerate() {
            if cell == '#' {
                trees.push((row as i32, col as i32));
            }
        }
    }

    // Fast coordinate lookup
    let tree_set: HashSet<(i32, i32)> = trees.iter().copied().collect();

    let mut total = 0u64;

    // Choose every possible pair of trees as a square side
    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let (r1, c1) = trees[i];
            let (r2, c2) = trees[j];

            let dr = r2 - r1;
            let dc = c2 - c1;

            // Perpendicular vector: (-dc, dr)
            let pr = -dc;
            let pc = dr;

            // Check the square on one side
            let c = (r1 + pr, c1 + pc);
            let d = (r2 + pr, c2 + pc);

            if tree_set.contains(&c) && tree_set.contains(&d) {
                total += 1;
            }

            // Check the square on the opposite side
            let c = (r1 - pr, c1 - pc);
            let d = (r2 - pr, c2 - pc);

            if tree_set.contains(&c) && tree_set.contains(&d) {
                total += 1;
            }
        }
    }

    // Each square was counted once for each of its four sides
    total / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "\
        #.#.#
        .....
        #.#.#
        .....
        #.#.#";
        assert_eq!(solve_part1(input), 5);
    }

    #[test]
    fn test_part2_five_squares() {
        let input = "\
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#";
        assert_eq!(solve_part2(input), 5);
    }

    #[test]
    fn test_part2_fully_filled_grid() {
        let input = "\
            #######
            #######
            #######
            #######
            #######
            #######
            #######";
        assert_eq!(solve_part2(input), 196);
    }
}
