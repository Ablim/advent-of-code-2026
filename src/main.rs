mod day_2;

fn main() {
    println!("Advent of Code 2026");
    println!("*******************");
    println!();

    println!("Part 1");
    let part_1 = day_2::solve_part_1();
    match part_1 {
        Ok(value) => println!("{value}"),
        Err(e) => eprintln!("{e}"),
    }

    println!();

    println!("Part 2");
    let part_2 = day_2::solve_part_2();
    match part_2 {
        Ok(value) => println!("{value}"),
        Err(e) => eprintln!("{e}"),
    }
}
