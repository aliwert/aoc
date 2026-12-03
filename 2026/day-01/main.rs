use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("2026/day-01/input.txt").expect("Input file could not be read");

    let answer = solve(&input);

    println!("Answer: {}", answer);
}

fn solve(input: &str) -> u64 {
    let mut counts: HashMap<u64, u64> = HashMap::new();

    // count occurrences of each id
    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let id: u64 = line.parse().expect("Invalid ID");

        *counts.entry(id).or_insert(0) += 1;
    }

    // sort ids by occurrence count (descending)
    let mut sorted: Vec<(u64, u64)> = counts.into_iter().collect();

    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    // take the three most common ids
    sorted.iter().take(3).map(|(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let input = "\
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

        assert_eq!(solve(input), 186276);
    }
}
