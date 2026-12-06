mod day_03;

fn main() {
    let raw_input = include_str!("../inputs/03.txt");
    let answer = day_03::part1(raw_input);
    println!("day_03");
    println!("\x1b[1;33mAnswer: {answer}\x1b[0m");
}
