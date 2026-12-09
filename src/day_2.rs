use indexmap::indexmap;
use std::{collections::VecDeque, io::Error};
const INPUT: &str = include_str!("input_day_2.txt");

pub fn solve_part_1() -> Result<String, Error> {
    let all_steps: Vec<_> = INPUT.chars().collect();
    let mut previous_step = 'r';
    let mut total_distance = 0;

    for step in &all_steps {
        let distance = get_distance(previous_step, *step);
        // println!("{previous_step} {step} {distance}");
        total_distance += distance;
        previous_step = *step;
    }

    Ok(total_distance.to_string())
}

pub fn solve_part_2() -> Result<String, Error> {
    let mut all_steps: VecDeque<_> = INPUT.chars().collect();
    let mut color_count_map = indexmap! {
        'r' => 0,
        'v' => 0,
        'b' => 0,
        'g' => 0,
        'y' => 0,
        'o' => 0,
    };

    while all_steps.len() > 0 {
        let step = all_steps.pop_front();

        match step {
            Some(color) => {
                if let Some(count) = color_count_map.get_mut(&color) {
                    *count += 1;
                }
            }
            None => panic!(),
        }
    }

    // println!("{:#?}", color_count_map);

    let mut current_way_point = 'r';
    let mut total_distance = 0;

    for (way_point, count) in color_count_map {
        if count == 0 {
            continue;
        }

        total_distance += get_distance(current_way_point, way_point) + count * 6 - 6;
        current_way_point = way_point;
    }

    Ok(total_distance.to_string())
}

fn get_distance(a: char, b: char) -> i32 {
    // roygbvroygbv
    match (a, b) {
        ('r', 'o') => 1,
        ('r', 'y') => 2,
        ('r', 'g') => 3,
        ('r', 'b') => 4,
        ('r', 'v') => 5,
        ('r', 'r') => 6,

        ('o', 'y') => 1,
        ('o', 'g') => 2,
        ('o', 'b') => 3,
        ('o', 'v') => 4,
        ('o', 'r') => 5,
        ('o', 'o') => 6,

        ('y', 'g') => 1,
        ('y', 'b') => 2,
        ('y', 'v') => 3,
        ('y', 'r') => 4,
        ('y', 'o') => 5,
        ('y', 'y') => 6,

        ('g', 'b') => 1,
        ('g', 'v') => 2,
        ('g', 'r') => 3,
        ('g', 'o') => 4,
        ('g', 'y') => 5,
        ('g', 'g') => 6,

        ('b', 'v') => 1,
        ('b', 'r') => 2,
        ('b', 'o') => 3,
        ('b', 'y') => 4,
        ('b', 'g') => 5,
        ('b', 'b') => 6,

        ('v', 'r') => 1,
        ('v', 'o') => 2,
        ('v', 'y') => 3,
        ('v', 'g') => 4,
        ('v', 'b') => 5,
        ('v', 'v') => 6,

        _ => panic!(),
    }
}
