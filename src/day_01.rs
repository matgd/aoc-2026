use std::{cmp::Reverse, collections::HashMap};

pub fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().expect("each line should be a number"))
        .collect()
}

pub fn part1(input: &str) -> i64 {
    let _data = parse(input);

    let mut counted = HashMap::new();

    for num in _data {
        *counted.entry(num).or_insert(0) += 1;
    }

    let mut ranked: Vec<_> = counted.into_iter().collect();
    ranked.sort_by_key(|pair| Reverse(pair.1));

    let top_3: Vec<_> = ranked.into_iter().take(3).collect();

    top_3.iter().map(|para| para.0).product()
}

pub fn part2(input: &str) -> i64 {
    let _data = parse(input);

    let mut counted = HashMap::new();

    for num in _data {
        *counted.entry(num).or_insert(0) += 1;
    }

    let mut ranked: Vec<_> = counted.into_iter().collect();
    ranked.sort_by_key(|pair| Reverse(pair.1));

    let last_3: Vec<_> = ranked.into_iter().rev().take(3).collect();

    last_3.iter().map(|para| para.0).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(include_str!("../inputs/01_1_example.txt")), 186276);
    }
}
