use std::collections::HashMap;

fn color_offset(prog: &String, from: char, to: char) -> usize {
    const MISSING_COLOR: &str = "color missing from program";

    let prog_count = prog.chars().count();
    let to_offset = prog.chars().position(|x| x == to).expect(MISSING_COLOR);
    let from_offset = prog.chars().position(|x| x == from).expect(MISSING_COLOR);

    if to_offset <= from_offset {
        return prog_count - from_offset + to_offset;
    }

    return to_offset - from_offset;
}

fn main() {
    let content = std::fs::read_to_string("input.txt").unwrap();
    let mut from = 'r'; // Always start on 'r' or red
    let program: String = "roygbv".to_string(); // Always the same program

    // ----- Part 1 -----

    let mut total_dist = 0;

    for c in content.trim().chars() {
        // Very crude implementation; iterate each char
        total_dist += color_offset(&program, from, c);
        from = c;
    }

    println!("Part 1: {}", total_dist);

    // ----- Part 2 -----

    let mut from = 'r'; // Always start on 'r' or red
    let mut total_dist = 0;
    let mut bucket: HashMap<char, u32> = HashMap::new();

    for c in content.trim().chars() {
        match bucket.insert(c, 1) {
            Some(x) => {
                bucket.insert(c, x + 1);
            }
            None => {}
        }
    }

    while !bucket.is_empty() {
        // Grab the next maximum color which has the highest total maximum distance
        let (next_color, distance) = bucket
            .keys()
            .map(|&c| (c, color_offset(&program, from, c)))
            .max_by_key(|&(_, distance)| distance)
            .unwrap();

        total_dist += distance;
        from = next_color;

        let remaining_color_count = bucket.get_mut(&next_color).unwrap();
        *remaining_color_count -= 1;
        if *remaining_color_count == 0 {
            bucket.remove(&next_color);
        }
    }

    println!("Part 2: {}", total_dist);
}
