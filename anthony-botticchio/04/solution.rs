use std::time::Instant;

fn fits_period(barcode: &str, period: usize) -> bool {
    let mut slots = vec![None::<char>; period];

    for (i, c) in barcode.chars().enumerate() {
        if c == '?' {
            continue;
        }

        let pos = i % period;
        match slots[pos] {
            Some(existing) if existing != c => return false,
            Some(_) => {}
            None => slots[pos] = Some(c),
        }
    }

    true
}

fn min_instructions(barcode: &str) -> usize {
    return (1..=barcode.len())
        .find(|&p| fits_period(barcode, p))
        .unwrap();
}

fn main() {
    let content = std::fs::read_to_string("input.txt").unwrap();

    // ----- Part 1 ------

    let start = Instant::now();
    let instructions: usize = content.lines().map(min_instructions).sum();
    let elapsed = start.elapsed();
    println!("Part 1: {instructions} in {elapsed:?} ms");

    // ----- Part 2 ------

    let start = Instant::now();
    let joined: String = content.lines().collect();
    let instructions = min_instructions(&joined);
    let elapsed = start.elapsed();
    println!("Part 2: {instructions} in {elapsed:?} ms");
}
