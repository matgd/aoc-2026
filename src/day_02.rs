use std::collections::HashMap;

pub fn part1(input: &str) -> u32 {
    println!("{}", &input);
    const WAYPOINT_ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let waypoint_distance_map: HashMap<(char, char), usize> = WAYPOINT_ORDER
        .iter()
        .enumerate()
        .flat_map(|(i, &from)| {
            WAYPOINT_ORDER.iter().enumerate().map(move |(j, &to)| {
                // steps forward from `from` to `to`, in 1..=n
                let d = (j + WAYPOINT_ORDER.len() - i - 1) % WAYPOINT_ORDER.len() + 1;
                ((from, to), d)
            })
        })
        .collect();

    let robot_program: Vec<char> = input.trim().chars().collect();

    let mut robot_at = WAYPOINT_ORDER[0];
    let mut travelled: u32 = 0;

    for robot_goes_to in robot_program {
        travelled += *waypoint_distance_map
            .get(&(robot_at, robot_goes_to))
            .unwrap() as u32;
        robot_at = robot_goes_to;
    }

    travelled
}

pub fn part2(input: &str) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_roygbv() {
        assert_eq!(part1("roygbv"), 11);
    }

    #[test]
    fn part1_vbgyor() {
        assert_eq!(part1("vbgyor"), 30);
    }

    #[test]
    fn part1_vvvvvv() {
        assert_eq!(part1("vvvvvv"), 35);
    }
}
