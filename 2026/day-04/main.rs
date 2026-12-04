use std::fs;

fn minimum_instructions(barcode: &str) -> usize {
    let chars = barcode.as_bytes();
    let n = chars.len();

    if n == 0 {
        return 0;
    }

    for len in 1..=n {
        let mut pattern = vec![None; len];
        let mut valid = true;

        for i in 0..n {
            let ch = chars[i];

            if ch == b'?' {
                continue;
            }

            let index = i % len;

            match pattern[index] {
                None => pattern[index] = Some(ch),

                Some(existing) if existing == ch => {}

                Some(_) => {
                    valid = false;
                    break;
                }
            }
        }

        if valid {
            return len;
        }
    }

    n
}

fn solve_part1(input: &str) -> usize {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| minimum_instructions(line.trim()))
        .sum()
}

fn solve_part2(input: &str) -> usize {
    // remove newlines by concatenating all lines
    let barcode: String = input.lines().collect();

    minimum_instructions(&barcode)
}

fn main() {
    let input = fs::read_to_string("2026/day-04/input.txt").expect("Input file could not be read");

    println!("Part 1: {}", solve_part1(&input));
    println!("Part 2: {}", solve_part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_examples() {
        assert_eq!(minimum_instructions("rgbrgbrgbr"), 3);
        assert_eq!(minimum_instructions("?rv"), 2);
        assert_eq!(minimum_instructions("o??v???y"), 5);
        assert_eq!(minimum_instructions("??bg?v??"), 4);
        assert_eq!(minimum_instructions("??b?????"), 1);
        assert_eq!(minimum_instructions("???"), 1);
    }

    #[test]
    fn test_part2_example() {
        let input = "\
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r";

        assert_eq!(solve_part2(input), 16);
    }
}
