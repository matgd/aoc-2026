mod day_01;
mod input;

use std::{
    io::IsTerminal,
    process::{Command, ExitCode},
};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let day = match args.first() {
        Some(day) => day
            .trim_start_matches("day_")
            .trim_start_matches("day")
            .parse::<u8>()
            .ok(),
        None => today_day(),
    };
    let Some(day) = day else {
        eprintln!("Could not determine the day. Pass it explicitly, e.g. `cargo run -- 1`.");
        return ExitCode::FAILURE;
    };
    let parts: Vec<u8> = match args.get(1) {
        Some(part) => match part.parse::<u8>() {
            Ok(part @ (1 | 2)) => vec![part],
            _ => {
                eprintln!("Unknown part `{part}`. Use 1 or 2.");
                return ExitCode::FAILURE;
            }
        },
        None => vec![1, 2],
    };

    let input_name = format!("{day:02}_1.txt");
    let raw_input = input::read(&input_name);

    for part in parts {
        let answer = match (day, part) {
            (1, 1) => day_01::part1(&raw_input),
            (1, 2) => day_01::part2(&raw_input),
            _ => {
                eprintln!("Unknown day `{day}`. Available: 01");
                return ExitCode::FAILURE;
            }
        };

        if std::io::stdout().is_terminal() {
            println!(
                "\x1b[1;36mDay {day:02}\x1b[0m  \x1b[1;35mPart {part}\x1b[0m  \x1b[1mInput: {input_name}\x1b[0m"
            );
            println!("\x1b[1;33mAnswer: {answer}\x1b[0m");
        } else {
            println!("Day {day:02}  Part {part}  Input: {input_name}");
            println!("Answer: {answer}");
        }
    }

    ExitCode::SUCCESS
}

fn today_day() -> Option<u8> {
    let output = Command::new("date").arg("+%d").output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()?.trim().parse().ok()
}
