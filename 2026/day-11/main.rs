use std::fs;

#[derive(Clone, Copy)]
enum Operation {
    Add(i64),
    Subtract(i64),
}

#[derive(Clone, Copy)]
struct Instruction {
    operation: Operation,
    condition: Option<(bool, i64)>,
}

fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();

            let operation = if parts[2] == "acc" {
                Operation::Add(parts[4].parse().unwrap())
            } else {
                Operation::Subtract(parts[2].parse().unwrap())
            };

            let condition = if parts.len() > 5 {
                Some((parts[7] == "<", parts[8].parse().unwrap()))
            } else {
                None
            };

            Instruction {
                operation,
                condition,
            }
        })
        .collect()
}

fn execute(instructions: &[Instruction], initial: i64) -> i64 {
    let mut acc = initial;

    for instruction in instructions {
        let should_execute = match instruction.condition {
            Some((true, y)) => acc < y,
            Some((false, y)) => acc > y,
            None => true,
        };

        if should_execute {
            acc = match instruction.operation {
                Operation::Add(value) => acc + value,
                Operation::Subtract(value) => value - acc,
            };
        }
    }

    acc
}

fn solve_part1(instructions: &[Instruction]) -> i64 {
    execute(instructions, 2026)
}

type Interval = (i64, i64);

fn normalize(intervals: &mut Vec<Interval>) {
    intervals.sort_unstable();

    let mut merged: Vec<Interval> = Vec::new();

    for (lo, hi) in intervals.drain(..) {
        if let Some(last) = merged.last_mut() {
            if lo <= last.1.saturating_add(1) {
                last.1 = last.1.max(hi);
                continue;
            }
        }

        merged.push((lo, hi));
    }

    *intervals = merged;
}

fn inverse_interval(interval: Interval, operation: Operation) -> Interval {
    let (lo, hi) = interval;

    match operation {
        Operation::Add(value) => (lo - value, hi - value),
        Operation::Subtract(value) => (value - hi, value - lo),
    }
}

fn solve_part2(instructions: &[Instruction]) -> i128 {
    let mut intervals = vec![(2026, 2026)];

    for instruction in instructions.iter().rev() {
        let mut next = Vec::new();

        for &(lo, hi) in &intervals {
            let inverse = inverse_interval((lo, hi), instruction.operation);

            match instruction.condition {
                None => {
                    next.push(inverse);
                }

                Some((is_less, threshold)) => {
                    if is_less {
                        // condition true: x < threshold
                        if inverse.0 <= threshold - 1 {
                            next.push((inverse.0, inverse.1.min(threshold - 1)));
                        }

                        // condition false: x >= threshold
                        if hi >= threshold {
                            next.push((lo.max(threshold), hi));
                        }
                    } else {
                        // condition true: x > threshold
                        if inverse.1 > threshold {
                            next.push((inverse.0.max(threshold + 1), inverse.1));
                        }

                        // condition false: x <= threshold
                        if lo <= threshold {
                            next.push((lo, hi.min(threshold)));
                        }
                    }
                }
            }
        }

        normalize(&mut next);
        intervals = next;
    }

    intervals
        .iter()
        .map(|(lo, hi)| (*hi as i128) - (*lo as i128) + 1)
        .sum()
}

fn main() {
    let input = fs::read_to_string("2026/day-11/input.txt").expect("Input file could not be read");

    let instructions = parse(&input);

    println!("Part 1: {}", solve_part1(&instructions));
    println!("Part 2: {}", solve_part2(&instructions));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359";

    #[test]
    fn test_part1() {
        let instructions = parse(EXAMPLE);
        assert_eq!(solve_part1(&instructions), 3545);
    }

    #[test]
    fn test_part2() {
        let instructions = parse(EXAMPLE);
        assert_eq!(solve_part2(&instructions), 40);
    }
}
