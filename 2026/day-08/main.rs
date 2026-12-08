fn find_step(index: u128, seed_length: u128) -> u128 {
    let mut low = 1u128;
    let mut high = 1u128;

    // find an upper bound for the step
    while seed_length + high * (high + 1) / 2 <= index {
        high *= 2;
    }

    // binary search for the first step containing index
    while low < high {
        let mid = low + (high - low) / 2;

        let length = seed_length + mid * (mid + 1) / 2;

        if length > index {
            high = mid;
        } else {
            low = mid + 1;
        }
    }

    low
}

fn get_char(seed: &str, mut index: u128) -> char {
    let seed: Vec<char> = seed.chars().collect();
    let seed_length = seed.len() as u128;

    while index >= seed_length {
        let step = find_step(index, seed_length);

        // len before the current step
        let previous_length = seed_length + (step - 1) * step / 2;

        // position inside the newly appended section
        let offset = index - previous_length;

        // map the position back to its source
        index = 2 * step - 2 - offset;
    }

    seed[index as usize]
}

fn solve(seed: &str, password_start: u128, password_length: usize) -> String {
    (0..password_length)
        .map(|i| get_char(seed, password_start - 1 + i as u128))
        .collect()
}

fn main() {
    let seed = "fbgqtsvj";
    let password_start = 1387u128;
    let password_length = 16usize;

    // part 1
    let part1 = solve(seed, password_start, password_length);

    println!("Part 1: {}", part1);

    // part 2
    let part2_start = password_start + 100_000_000_000_000;

    let part2 = solve(seed, part2_start, password_length);

    println!("Part 2: {}", part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        assert_eq!(solve("abcde", 60, 8), "dceacbed");
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(solve("abcde", 100_000_000_000_060, 8), "edebcaac");
    }

    #[test]
    fn test_part1_input() {
        assert_eq!(solve("fbgqtsvj", 1387, 16).len(), 16);
    }

    #[test]
    fn test_part2_input() {
        assert_eq!(solve("fbgqtsvj", 100_000_000_001_387, 16).len(), 16);
    }
}
