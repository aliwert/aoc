use std::collections::{HashMap, HashSet};
use std::fs;

#[derive(Clone)]
enum Relation {
    At(String, f64, f64),
    Offset(String, String, f64, f64),
    Between(String, String, String),
}

fn parse(input: &str) -> (Vec<String>, Vec<Relation>) {
    let mut names = HashSet::new();
    let mut relations = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let Some((name, rest)) = line.split_once(" is ") else {
            continue;
        };

        names.insert(name.to_string());

        if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = coords.split_once(',').unwrap();

            relations.push(Relation::At(
                name.to_string(),
                x.parse().unwrap(),
                y.parse().unwrap(),
            ));
        } else if let Some(other) = rest.strip_prefix("between ") {
            let (a, b) = other.split_once(" and ").unwrap();

            names.insert(a.to_string());
            names.insert(b.to_string());

            relations.push(Relation::Between(
                name.to_string(),
                a.to_string(),
                b.to_string(),
            ));
        } else if let Some((offset, other)) = rest.split_once(" from ") {
            let (dx, dy) = offset.split_once(',').unwrap();

            names.insert(other.to_string());

            relations.push(Relation::Offset(
                name.to_string(),
                other.to_string(),
                dx.parse().unwrap(),
                dy.parse().unwrap(),
            ));
        }
    }

    let mut names: Vec<String> = names.into_iter().collect();
    names.sort();

    (names, relations)
}

fn solve_linear(n: usize, equations: Vec<(Vec<(usize, f64)>, f64)>) -> Vec<Option<f64>> {
    let mut matrix = Vec::new();

    for (terms, rhs) in equations {
        let mut row = vec![0.0; n + 1];

        for (index, coefficient) in terms {
            row[index] += coefficient;
        }

        row[n] = rhs;
        matrix.push(row);
    }

    let mut pivot_row = 0;
    let mut pivots = vec![None; n];

    for col in 0..n {
        if pivot_row >= matrix.len() {
            break;
        }

        let best = (pivot_row..matrix.len())
            .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()));

        let Some(best) = best else {
            continue;
        };

        if matrix[best][col].abs() < 1e-9 {
            continue;
        }

        matrix.swap(pivot_row, best);

        let divisor = matrix[pivot_row][col];

        for j in col..=n {
            matrix[pivot_row][j] /= divisor;
        }

        let pivot = matrix[pivot_row].clone();

        for r in 0..matrix.len() {
            if r == pivot_row {
                continue;
            }

            let factor = matrix[r][col];

            if factor.abs() < 1e-12 {
                continue;
            }

            for j in col..=n {
                matrix[r][j] -= factor * pivot[j];
            }
        }

        pivots[col] = Some(pivot_row);
        pivot_row += 1;
    }

    let mut result = vec![None; n];

    for col in 0..n {
        let Some(row) = pivots[col] else {
            continue;
        };

        let determined = (0..n).all(|j| j == col || matrix[row][j].abs() < 1e-8);

        if determined {
            result[col] = Some(matrix[row][n]);
        }
    }

    result
}

fn format_number(value: f64) -> String {
    if (value - value.round()).abs() < 1e-8 {
        format!("{:.0}", value)
    } else {
        format!("{}", value)
    }
}

fn print_result(label: &str, x: Option<f64>, y: Option<f64>) {
    match (x, y) {
        (Some(x), Some(y)) => {
            println!("{}: {},{}", label, format_number(x), format_number(y));
        }
        _ => {
            println!("{}: unresolved", label);
        }
    }
}

fn main() {
    let input = fs::read_to_string("2026/day-07/input.txt").expect("Cannot read input");

    let (names, relations) = parse(&input);

    let indices: HashMap<String, usize> = names
        .iter()
        .enumerate()
        .map(|(i, name)| (name.clone(), i))
        .collect();

    let n = names.len();

    let mut equations_x = Vec::new();
    let mut equations_y = Vec::new();

    for relation in relations {
        match relation {
            Relation::At(name, x, y) => {
                let a = indices[&name];

                equations_x.push((vec![(a, 1.0)], x));
                equations_y.push((vec![(a, 1.0)], y));
            }

            Relation::Offset(name, other, dx, dy) => {
                let a = indices[&name];
                let b = indices[&other];

                equations_x.push((vec![(a, 1.0), (b, -1.0)], dx));

                equations_y.push((vec![(a, 1.0), (b, -1.0)], dy));
            }

            Relation::Between(name, a, b) => {
                let p = indices[&name];
                let q = indices[&a];
                let r = indices[&b];

                equations_x.push((vec![(p, 2.0), (q, -1.0), (r, -1.0)], 0.0));

                equations_y.push((vec![(p, 2.0), (q, -1.0), (r, -1.0)], 0.0));
            }
        }
    }

    let x = solve_linear(n, equations_x);
    let y = solve_linear(n, equations_y);

    println!("Locations: {}", n);

    // Part 1: SHOVEL
    println!("\nPart 1:");

    if let Some(&index) = indices.get("SHOVEL") {
        print_result("Answer", x[index], y[index]);
    } else {
        println!("SHOVEL not found");
    }

    // Part 2: X
    println!("\nPart 2:");

    if let Some(&index) = indices.get("X") {
        print_result("Answer", x[index], y[index]);
    } else {
        println!("X not found");
    }
}
