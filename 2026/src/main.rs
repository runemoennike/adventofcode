use std::env;

mod days;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: aoc2026 <day> <part>");
        return;
    }

    let day: i32 = match args[1].trim().parse() {
        Ok(n) => n,
        Err(_err) => {
            eprintln!("Day must be an integer");
            return;
        }
    };

    let part: i32 = match args[2].trim().parse() {
        Ok(n @ 1..=2) => n,
        _ => {
            eprintln!("Part must be 1 or 2.");
            return;
        }
    };

    println!("Day: {day}");

    let input = read_input(day);

    match (day, part) {
        (1, 1) => println!("{}", days::day_01::part_1(&input)),
        (1, 2) => println!("{}", days::day_01::part_2(&input)),
        _ => eprintln!("Day {day} not found."),
    }
}

fn read_input(day: i32) -> String {
    match std::fs::read_to_string(format!("puzzle_input/day_{day:02}.txt")) {
        Ok(contents) => contents,
        Err(err) => panic!("Unable to find puzzle input for day {day}: {err}"),
    }
}
