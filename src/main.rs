mod day_1;

fn main() {
    println!("Advent of Code 2026");
    println!("*******************");
    println!();

    println!("Part 1");
    let part_1 = day_1::solve_part_1();
    match part_1 {
        Ok(value) => println!("{value}"),
        Err(e) => eprintln!("{e}"),
    }

    println!();

    let part_2 = 0;
    println!("Part 2");
    println!("{part_2}");
}
