mod day_01;

fn main() {
    let raw_input = include_str!("../inputs/01.txt");
    let answer = day_01::part1(raw_input);
    println!("day_01");
    println!("\x1b[1;33mAnswer: {answer}\x1b[0m");
}
