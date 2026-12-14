use std::{cmp::min, io::Error};

const INPUT: &str = include_str!("input_day_3.txt");

pub fn solve_part_1() -> Result<String, Error> {
    let map: Vec<Vec<char>> = INPUT.lines().map(|line| line.chars().collect()).collect();
    let row_count = map.len();
    let column_count = map[0].len();
    let max_edge_len = min(row_count, column_count);
    let mut square_count = 0;

    println!("{row_count}");
    println!("{column_count}");

    for r in 0..(row_count - 1) {
        for c in 0..(column_count - 1) {
            for edge_len in 1..max_edge_len {
                if r + edge_len >= row_count || c + edge_len >= column_count {
                    continue;
                }

                let top_left = map[r][c];
                let top_right = map[r][c + edge_len];
                let bottom_left = map[r + edge_len][c];
                let bottom_right = map[r + edge_len][c + edge_len];

                if top_left == '#' && top_right == '#' && bottom_left == '#' && bottom_right == '#'
                {
                    square_count += 1;
                }
            }
        }
    }

    Ok(square_count.to_string())
}

pub fn solve_part_2() -> Result<String, Error> {
    Ok(0.to_string())
}
