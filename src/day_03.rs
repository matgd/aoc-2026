#[derive(Eq, PartialEq, Debug, Copy, Clone)]
struct Point(i32, i32);

pub fn part1(input: &str) -> usize {
    let mut points: Vec<Point> = Vec::new();
    let lines = input.lines();

    for (i, line) in lines.enumerate() {
        for (j, char) in line.chars().enumerate() {
            if char == '#' {
                points.push(Point(i as i32, j as i32));
            }
        }
    }

    let mut found_rectangles = 0;
    for (pt_ai, pt_a) in points.iter().enumerate() {
        for pt_bi in pt_ai + 1..points.len() {
            let pt_b = &points[pt_bi];
            let x_distance = pt_b.0 - pt_a.0;
            let y_distance = pt_b.1 - pt_a.1;

            if x_distance == 0 || y_distance == 0 {
                continue;
            }

            // has to be square
            if x_distance.abs() != y_distance.abs() {
                continue;
            }

            let pt_order: [Point; 4] = match (x_distance > 0, y_distance > 0) {
                (false, false) => [
                    *pt_b,
                    Point(pt_a.0 + y_distance, pt_a.1),
                    Point(pt_a.0, pt_a.1 + x_distance),
                    *pt_a,
                ],
                (true, true) => [
                    *pt_a,
                    Point(pt_a.0, pt_a.1 + x_distance),
                    Point(pt_a.0 + y_distance, pt_a.1),
                    *pt_b,
                ],
                (true, false) => [
                    *pt_a,
                    Point(pt_a.0 + x_distance, pt_a.1),
                    Point(pt_a.0 + x_distance, pt_a.1 + y_distance),
                    Point(pt_a.0, pt_a.1 + y_distance),
                ],
                (false, true) => [
                    *pt_a,
                    Point(pt_a.0, pt_a.1 + y_distance),
                    Point(pt_a.0 + x_distance, pt_a.1 + y_distance),
                    Point(pt_a.0 + x_distance, pt_a.1),
                ],
            };

            if pt_order.iter().all(|pt| points.contains(pt)) {
                found_rectangles += 1;
            }
        }
    }
    found_rectangles / 2
}
