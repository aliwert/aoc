use std::collections::{HashSet, VecDeque};
use std::fs;

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u128),
    Multiply(u128),
    Divide(u128),
    Replace(u8, u8),
    Oct,
    Backspace,
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let mut buttons = Vec::new();

    for token in input.split_whitespace() {
        let token = token.trim_matches(|c| c == '[' || c == ']');

        let button = if token == "oct" {
            Button::Oct
        } else if token == "bksp" {
            Button::Backspace
        } else if let Some((a, b)) = token.split_once("->") {
            Button::Replace(a.parse().unwrap(), b.parse().unwrap())
        } else if let Some(value) = token.strip_prefix('*') {
            Button::Multiply(value.parse().unwrap())
        } else if let Some(value) = token.strip_prefix('/') {
            Button::Divide(value.parse().unwrap())
        } else {
            Button::Append(token.parse().unwrap())
        };

        buttons.push(button);
    }

    buttons
}

fn apply_button(value: u128, button: Button) -> u128 {
    let result = match button {
        Button::Append(a) => {
            if value == 0 {
                a
            } else {
                format!("{}{}", value, a).parse().unwrap()
            }
        }

        Button::Multiply(a) => value * a,

        Button::Divide(a) => value / a,

        Button::Replace(a, b) => value
            .to_string()
            .chars()
            .map(|c| {
                if c == (b'0' + a) as char {
                    (b'0' + b) as char
                } else {
                    c
                }
            })
            .collect::<String>()
            .parse()
            .unwrap(),

        Button::Oct => format!("{:o}", value).parse().unwrap(),

        Button::Backspace => value / 10,
    };

    if result > 9999 { value } else { result }
}

fn solve_part1(input: &str) -> u128 {
    let buttons = parse_buttons(input);

    let mut reachable = HashSet::new();
    reachable.insert(0u128);

    let mut current = HashSet::new();
    current.insert(0u128);

    for _ in 0..3 {
        let mut next = HashSet::new();

        for &value in &current {
            for &button in &buttons {
                let result = apply_button(value, button);

                next.insert(result);
                reachable.insert(result);
            }
        }

        current = next;
    }

    reachable.iter().sum()
}

fn solve_part2(input: &str) -> u128 {
    let buttons = parse_buttons(input);

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    visited.insert(0u128);
    queue.push_back(0u128);

    while let Some(value) = queue.pop_front() {
        for &button in &buttons {
            let next = apply_button(value, button);

            if visited.insert(next) {
                queue.push_back(next);
            }
        }
    }

    visited.iter().sum()
}

fn main() {
    let input = fs::read_to_string("2026/day-05/input.txt").expect("Input file could not be read");

    println!("Part 1: {}", solve_part1(&input));
    println!("Part 2: {}", solve_part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(solve_part1(input), 4268);
    }

    #[test]
    fn test_part2_example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        assert_eq!(solve_part2(input), 35332647);
    }
}
