use std::{env, process::ExitCode};

mod days;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    let [_, day, part] = args.as_slice() else {
        eprintln!("Usage: aoc2026 <day> <part>");
        return ExitCode::FAILURE;
    };

    let Ok(day) = day.trim().parse::<i32>() else {
        eprintln!("Day must be an integer");
        return ExitCode::FAILURE;
    };

    let Ok(part @ 1..=2) = part.parse::<i32>() else {
        eprintln!("Part must be 1 or 2.");
        return ExitCode::FAILURE;
    };

    println!("Day: {day}");
    println!("Part: {part}");

    let Ok(input) = std::fs::read_to_string(format!("puzzle_input/day_{day:02}.txt")) else {
        eprintln!("Unable to read puzzle input for day {day}.");
        return ExitCode::FAILURE;
    };

    match (day, part) {
        (1, 1) => println!("{}", days::day_01::part_1(&input)),
        (1, 2) => println!("{}", days::day_01::part_2(&input)),
        (2, 1) => println!("{}", days::day_02::part_1(&input)),
        (2, 2) => println!("{}", days::day_02::part_2(&input)),
        (3, 1) => println!("{}", days::day_03::part_1(&input)),
        (3, 2) => println!("{}", days::day_03::part_2(&input)),
        (4, 1) => println!("{}", days::day_04::part_1(&input)),
        (4, 2) => println!("{}", days::day_04::part_2(&input)),
        (5, 1) => println!("{}", days::day_05::part_1(&input)),
        (5, 2) => println!("{}", days::day_05::part_2(&input)),
        (6, 1) => println!("{}", days::day_06::part_1(&input)),
        _ => {
            eprintln!("Day {day} not found.");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
