use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("2026/day-01/input.txt").expect("Input file could not be read");

    println!("Part 1: {}", solve_part1(&input));
    println!("Part 2: {}", solve_part2(&input));
}

fn count_ids(input: &str) -> HashMap<u64, u64> {
    let mut counts = HashMap::new();

    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let id: u64 = line.parse().expect("Invalid ID");

        *counts.entry(id).or_insert(0) += 1;
    }

    counts
}

fn solve_part1(input: &str) -> u64 {
    let mut sorted: Vec<_> = count_ids(input).into_iter().collect();

    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    sorted.iter().take(3).map(|(id, _)| id).product()
}

fn solve_part2(input: &str) -> u64 {
    let mut sorted: Vec<_> = count_ids(input).into_iter().collect();

    sorted.sort_by(|a, b| a.1.cmp(&b.1));

    sorted.iter().take(3).map(|(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(solve_part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solve_part2(EXAMPLE), 193050);
    }
}
