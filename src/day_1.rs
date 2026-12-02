use std::io::{Error, ErrorKind::NotFound};
const INPUT: &str = include_str!("input_day_1.txt");

pub fn solve_part_1() -> Result<String, Error> {
    let numbers: Vec<i32> = INPUT
        .lines()
        .filter_map(|line| line.trim().parse::<i32>().ok())
        .collect();
    let first = numbers.first();

    match first {
        Some(x) => Ok(x.to_string()),
        None => Err(Error::new(NotFound, "Input file is empty".to_string())),
    }
}
