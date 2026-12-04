use std::{collections::HashMap, io::Error};
const INPUT: &str = include_str!("input_day_1.txt");

pub fn solve_part_1() -> Result<String, Error> {
    let numbers: Vec<i32> = INPUT
        .lines()
        .filter_map(|line| line.trim().parse::<i32>().ok())
        .collect();

    let mut groups = HashMap::<i32, i32>::new();
    for n in &numbers {
        *groups.entry(*n).or_insert(0) += 1;
    }

    // println!("{:#?}", groups);

    let mut groups_sorted: Vec<_> = groups.iter().collect();
    groups_sorted.sort_by_key(|&(_, value)| *value);
    groups_sorted.reverse();

    // println!("{:#?}", groups_sorted);

    let top_3: Vec<_> = groups_sorted.iter().take(3).collect();

    // println!("{:#?}", top_3);

    let result = top_3[0].0 * top_3[1].0 * top_3[2].0;

    Ok(result.to_string())
}

pub fn solve_part_2() -> Result<String, Error> {
    let numbers: Vec<i32> = INPUT
        .lines()
        .filter_map(|line| line.trim().parse::<i32>().ok())
        .collect();

    let mut groups = HashMap::<i32, i32>::new();
    for n in &numbers {
        *groups.entry(*n).or_insert(0) += 1;
    }

    // println!("{:#?}", groups);

    let mut groups_sorted: Vec<_> = groups.iter().collect();
    groups_sorted.sort_by_key(|&(_, value)| *value);

    // println!("{:#?}", groups_sorted);

    let top_3: Vec<_> = groups_sorted.iter().take(3).collect();

    // println!("{:#?}", top_3);

    let result = top_3[0].0 * top_3[1].0 * top_3[2].0;

    Ok(result.to_string())
}
