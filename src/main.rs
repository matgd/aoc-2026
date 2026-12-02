mod day_02;

fn main() {
    let raw_input = include_str!("../inputs/02.txt");
    let answer = day_02::part2(raw_input);
    println!("day_02");
    println!("\x1b[1;33mAnswer: {answer}\x1b[0m");
}
