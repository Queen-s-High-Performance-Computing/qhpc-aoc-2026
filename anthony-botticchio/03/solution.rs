use std::{collections::HashSet, time::Instant};

const TREE: char = '#';

fn evaluate_squares(grid: &[Vec<char>], trees: &[(usize, usize)]) -> usize {
    let mut count = 0;

    // Crude exhaustive search of squares from candidates
    for &(row, col) in trees {
        let room_below = grid.len() - 1 - row;
        let room_right = grid[row].len() - 1 - col;

        // So we need the minimum length side we can search for a tree with. Example:
        // (row, col)           (row, col + side)
        //
        // (row + side, col)    (row + side, col + side)
        for side in 1..=room_below.min(room_right) {
            let bottom = row + side;
            let right = col + side;

            if grid[bottom][right] == TREE && grid[row][right] == TREE && grid[bottom][col] == TREE
            {
                count += 1;
            }
        }
    }

    count
}

fn evaluate_rotated_squares(grid: &[Vec<char>], trees: &[(usize, usize)]) -> usize {
    let mut squares = HashSet::new();

    for &(row, col) in trees {
        let nearby = trees
            .iter()
            .copied()
            .filter(|&(cand_row, cand_col)| cand_row >= row && cand_col >= col);
        for candidate in nearby {
            if candidate.0 == row && candidate.1 == col {
                continue;
            }

            let polar = polar((row, col), (candidate.0, candidate.1));
            let corners = is_square_from_polar(grid, polar, candidate);

            if let [third, fourth] = corners.as_slice() {
                let mut square = [(row, col), (candidate.0, candidate.1), *third, *fourth];
                square.sort_unstable(); // Keeps ordering consistent so any other candidates
                // matching these corners would fail to insert
                squares.insert(square);
            }
        }
    }

    squares.len()
}

// This solution can only work if 'fn polar()' is completely invertable. As we have to other way to verify
// if we rotate and extend this polar by 'pi/2' radians 4 times from the origin that we'd end up
// back where we started.
fn polar(origin: (usize, usize), dest: (usize, usize)) -> (f32, f32) {
    let dx = dest.1 as f32 - origin.1 as f32;
    let dy = dest.0 as f32 - origin.0 as f32;
    let radius = dx.hypot(dy);
    let theta = dy.atan2(dx);

    (radius, theta)
}

fn is_square_from_polar(
    grid: &[Vec<char>],
    polar: (f32, f32),
    first_candidate: (usize, usize),
) -> Vec<(usize, usize)> {
    let mut candidates: Vec<(usize, usize)> = Vec::with_capacity(2);
    let mut candidate = first_candidate;

    // Using polar representation, apply interpolation by pi/2 radians from first_predicate
    for turn in 1..=2 {
        let angle = polar.1 - turn as f32 * (std::f32::consts::FRAC_PI_2);
        let cand_row = (candidate.0 as f32 + polar.0 * angle.sin()).round() as isize;
        let cand_col = (candidate.1 as f32 + polar.0 * angle.cos()).round() as isize;

        if cand_row < 0 || cand_col < 0 {
            return Vec::new();
        }

        let cand_row = cand_row as usize;
        let cand_col = cand_col as usize;

        if cand_row >= grid.len()
            || cand_col >= grid[cand_row].len()
            || grid[cand_row][cand_col] != TREE
        {
            return Vec::new();
        }

        candidate = (cand_row, cand_col);
        candidates.push(candidate);
    }

    candidates
}

fn main() {
    let content = std::fs::read_to_string("input.txt").unwrap();
    let mut trees = Vec::new();
    let grid: Vec<_> = content
        .lines()
        .map(|s| s.chars().collect::<Vec<char>>())
        .collect::<Vec<_>>();

    for (row, character_cols) in grid.iter().enumerate() {
        for (col, character) in character_cols.iter().enumerate() {
            if *character == TREE {
                trees.push((row, col));
            }
        }
    }

    // ----- Part 1 -----

    let start = Instant::now();
    let count = evaluate_squares(&grid, &trees);
    let elapsed = start.elapsed();

    println!("Part 1: {count} in {elapsed:?} ms");

    // ----- Part 2 -----

    let start = Instant::now();
    let count = evaluate_rotated_squares(&grid, &trees);
    let elapsed = start.elapsed();

    println!("Part 2: {count} in {elapsed:?} ms");
}
