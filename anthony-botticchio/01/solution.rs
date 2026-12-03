use std::collections::HashMap;

fn main() {
    let content = std::fs::read_to_string("input.txt").unwrap();

    // ----- Part 1 -----

    let mut map1: HashMap<u32, u32> = HashMap::new();
    let lines1 = content
        .lines()
        .map(|x| x.parse::<u32>().unwrap())
        .collect::<Vec<u32>>();

    for line in lines1 {
        match map1.insert(line, 1) {
            Some(x) => {
                let _ = map1.insert(line, x + 1);
            }
            None => {}
        }
    }

    let mut tup1 = (u32::MIN, u32::MIN);
    let mut tup2 = (u32::MIN, u32::MIN);
    let mut tup3 = (u32::MIN, u32::MIN);

    for (k, v) in &map1 {
        if tup1.1 < *v {
            tup1 = (*k, *v);
        }
    }

    map1.remove(&tup1.0);

    for (k, v) in &map1 {
        if tup2.1 < *v {
            tup2 = (*k, *v);
        }
    }

    map1.remove(&tup2.0);

    for (k, v) in &map1 {
        if tup3.1 < *v {
            tup3 = (*k, *v);
        }
    }

    map1.remove(&tup3.0);

    println!("Part 1: {}", tup1.0 * tup2.0 * tup3.0);

    // ----- Part 2 -----

    let mut map2: HashMap<u32, u32> = HashMap::new();
    let lines2 = content
        .lines()
        .map(|x| x.parse::<u32>().unwrap())
        .collect::<Vec<u32>>();

    for line in lines2 {
        match map2.insert(line, 1) {
            Some(x) => {
                let _ = map2.insert(line, x + 1);
            }
            None => {}
        }
    }

    let mut tup1 = (u32::MAX, u32::MAX);
    let mut tup2 = (u32::MAX, u32::MAX);
    let mut tup3 = (u32::MAX, u32::MAX);

    for (k, v) in &map2 {
        if tup1.1 > *v {
            tup1 = (*k, *v);
        }
    }

    map2.remove(&tup1.0);

    for (k, v) in &map2 {
        if tup2.1 > *v {
            tup2 = (*k, *v);
        }
    }

    map2.remove(&tup2.0);

    for (k, v) in &map2 {
        if tup3.1 > *v {
            tup3 = (*k, *v);
        }
    }

    map2.remove(&tup3.0);

    println!("Part 2: {}", tup1.0 * tup2.0 * tup3.0);
}
