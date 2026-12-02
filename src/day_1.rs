use std::io::Error;
const INPUT: &str = include_str!("input_day_1.txt");

pub fn solve_part_1() -> Result<String, Error> {
    let numbers: i32 = INPUT
        .lines()
        .filter_map(|line| line.trim().parse::<i32>().ok())
        .sum();
    Ok(numbers.to_string())
}
