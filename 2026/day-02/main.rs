use std::fs;

fn main() {
    let input = fs::read_to_string("2026/day-02/input.txt").expect("Input file could not be read");

    println!("Part 1: {}", solve_part1(&input));
    println!("Part 2: {}", solve_part2(&input));
}

fn color_index(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid color: {}", color),
    }
}

fn solve_part1(input: &str) -> u128 {
    let mut position: u128 = 0;
    let mut total_distance: u128 = 0;

    for color in input.trim().chars() {
        let target = color_index(color) as u128;
        let current = position % 6;

        let mut distance = (target + 6 - current) % 6;

        if distance == 0 {
            distance = 6;
        }

        position += distance;
        total_distance += distance;
    }

    total_distance
}

fn solve_part2(input: &str) -> u128 {
    let mut counts = [0u64; 6];

    // Count how many instructions remain for each color
    for color in input.trim().chars() {
        counts[color_index(color)] += 1;
    }

    let mut position: usize = 0;
    let mut total_distance: u128 = 0;

    // Continue until all instructions are used
    while counts.iter().any(|&count| count > 0) {
        // Try distances from longest to shortest
        for distance in (1..=6).rev() {
            let target = (position + distance) % 6;

            if counts[target] > 0 {
                // Use this instruction
                counts[target] -= 1;

                // Move the robot
                position = target;
                total_distance += distance as u128;

                break;
            }
        }
    }

    total_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(solve_part1("obbvb"), 16);
        assert_eq!(solve_part1("roygbv"), 11);
        assert_eq!(solve_part1("vbgyor"), 30);
        assert_eq!(solve_part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solve_part2("rybryb"), 32);
        assert_eq!(solve_part2("vrvbvg"), 33);
        assert_eq!(solve_part2("groovyyoyo"), 55);
        assert_eq!(solve_part2("roygbvroygbvroygbv"), 103);
    }
}
