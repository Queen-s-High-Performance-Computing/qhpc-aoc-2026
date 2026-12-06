use std::collections::HashSet;
use std::time::Instant;

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn parse(token: &str) -> Button {
        let inner = token.trim_matches(|c| c == '[' || c == ']');

        if let Some(x) = inner.strip_prefix('*') {
            Button::Multiply(x.parse().unwrap())
        } else if let Some(x) = inner.strip_prefix('/') {
            Button::Divide(x.parse().unwrap())
        } else if let Some((a, b)) = inner.split_once("->") {
            Button::Replace(a.to_string(), b.to_string())
        } else if inner == "oct" {
            Button::Octal
        } else if inner == "bksp" {
            Button::Backspace
        } else {
            Button::Append(inner.parse().unwrap())
        }
    }

    fn press(&self, value: u64) -> u64 {
        // This was difficult
        match self {
            Button::Append(a) if value == 0 => *a,
            Button::Append(a) => format!("{value}{a}").parse().unwrap(),
            Button::Multiply(a) => value * a,
            Button::Divide(a) => value / a,
            Button::Replace(from, to) => value.to_string().replace(from, to).parse().unwrap(),
            Button::Octal => format!("{value:o}").parse().unwrap(),
            Button::Backspace => value / 10,
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::parse).collect()
}

fn reachable_sum(buttons: &[Button], presses: usize) -> u64 {
    let mut seen: HashSet<u64> = HashSet::from([0]);

    for _ in 0..presses {
        // Need to clone as we are inserting into it
        for val in seen.clone() {
            for button in buttons {
                seen.insert(button.press(val));
            }
        }
    }

    seen.into_iter().sum()
}

fn reachable_sum_in_digits(buttons: &[Button], digits: u32) -> u64 {
    let limit = 10_u64.pow(digits);
    let mut sums: HashSet<u64> = HashSet::from([0]);
    let mut new_sums: HashSet<u64> = HashSet::from([0]);

    while !new_sums.is_empty() {
        // Use next to track new sums
        let mut next_sums = HashSet::new();

        // Only search for new candidates in those that were new from the preivous round
        for &val in &new_sums {
            for button in buttons {
                let result = button.press(val);
                if result < limit && sums.insert(result) {
                    // Only when we get a new result within the limit do we add it to our new set
                    next_sums.insert(result);
                }
            }
        }

        new_sums = next_sums;
    }

    sums.into_iter().sum()
}

fn main() {
    let content = std::fs::read_to_string("input.txt").unwrap();
    let buttons = parse_buttons(&content);

    // ----- Part 1 -----

    let start = Instant::now();
    let total = reachable_sum(&buttons, 3);
    let elapsed = start.elapsed();
    println!("Part 1: {total} in {elapsed:?}");

    // ----- Part 2 -----

    let start = Instant::now();
    let total = reachable_sum_in_digits(&buttons, 4);
    let elapsed = start.elapsed();
    println!("Part 2: {total} in {elapsed:?}");
}
