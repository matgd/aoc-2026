mod day_01;
mod input;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let day = args
        .first()
        .map(String::as_str)
        .unwrap_or("01")
        .trim_start_matches("day_")
        .trim_start_matches("day")
        .parse::<u8>();
    let part = args.get(1).map(String::as_str).unwrap_or("1").parse::<u8>();

    let day = match day {
        Ok(day) => day,
        Err(_) => {
            eprintln!(
                "Invalid day `{}`.",
                args.first().map(String::as_str).unwrap_or("01")
            );
            return ExitCode::FAILURE;
        }
    };
    let part = match part {
        Ok(part @ (1 | 2)) => part,
        _ => {
            eprintln!(
                "Unknown part `{}`. Use 1 or 2.",
                args.get(1).map(String::as_str).unwrap_or("1")
            );
            return ExitCode::FAILURE;
        }
    };

    let input_name = format!("{day:02}_1.txt");
    let raw_input = input::read(&input_name);

    let answer = match (day, part) {
        (1, 1) => day_01::part1(&raw_input),
        (1, 2) => day_01::part2(&raw_input),
        _ => {
            eprintln!("Unknown day `{day}`. Available: 01");
            return ExitCode::FAILURE;
        }
    };

    println!("Day: {day:02}");
    println!("Part: {part}");
    println!("Input: {input_name}");
    println!("Answer: {answer}");
    ExitCode::SUCCESS
}
