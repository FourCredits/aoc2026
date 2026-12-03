use std::{
    collections::{BTreeSet, HashSet},
    io,
};

pub fn day03() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day03.txt")?;
    println!("Day 03 part 1: {}", part1(&input));
    println!("Day 03 part 2: {}", part2(&input));
    Ok(())
}

fn part1(input: &str) -> u32 {
    let num_rows = input.trim().lines().count();
    let mut points = HashSet::new();
    for (row, line) in input.trim().lines().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((row, col));
            }
        }
    }

    let mut squares = 0;
    for &(r1, c1) in points.iter() {
        for r2 in r1 + 1..num_rows {
            let c2 = c1 + (r2 - r1);
            if points.contains(&(r2, c1))
                && points.contains(&(r1, c2))
                && points.contains(&(r2, c2))
            {
                squares += 1;
            }
        }
    }
    squares
}

fn part2(input: &str) -> u32 {
    let mut points = HashSet::new();
    for (row, line) in input.trim().lines().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((row as i32, col as i32));
            }
        }
    }

    let mut squares = 0;
    let mut seen_squares: BTreeSet<BTreeSet<(i32, i32)>> = BTreeSet::new();
    let mut redundant_squares = 0;
    for &p1 @ (r1, c1) in points.iter() {
        for &p2 @ (r2, c2) in points.iter().filter(|&&p2| p2 != p1) {
            let difference = (r2 - r1, c2 - c1);
            let p3 = add_points(p2, rotate90(difference));
            let p4 = add_points(p3, rotate90(rotate90(difference)));
            if points.contains(&p3) && points.contains(&p4) {
                let square = BTreeSet::from([p1, p2, p3, p4]);
                if seen_squares.insert(square) {
                    squares += 1;
                } else {
                    redundant_squares += 1;
                }
            }
        }
    }
    eprintln!("redundant squares: {redundant_squares}");
    squares
}

fn rotate90((x, y): (i32, i32)) -> (i32, i32) {
    (y, -x)
}

fn add_points((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> (i32, i32) {
    (x1 + x2, y1 + y2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_practice() {
        let examples = [
            (1, "#...#\n.....\n.....\n.....\n#...#"),
            (2, "#...#\n.....\n..#.#\n.....\n#.#.#"),
            (2, ".##..\n.##.#\n.....\n#.##.\n..##."),
            (30, "#####\n#####\n#####\n#####\n#####"),
        ];
        for (expected, input) in examples {
            assert_eq!(expected, part1(input));
        }
    }

    #[test]
    fn part1_real() {
        let input = include_str!("../inputs/real/day03.txt");
        assert_eq!(366, part1(input));
    }

    #[test]
    fn part2_practice() {
        let examples = [
            (1, "#...#\n.....\n.....\n.....\n#...#"),
            (1, ".#...\n....#\n.....\n#....\n...#."),
            (1, "..#..\n.....\n#...#\n.....\n..#.."),
            (
                1,
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
            ),
            (
                6,
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            ),
            (
                6,
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
            ),
            (5, "#.###\n.##.#\n##.##\n.#.#.\n.##.#"),
            (
                196,
                "#######\n#######\n#######\n#######\n#######\n#######\n#######",
            ),
        ];
        for (expected, input) in examples {
            assert_eq!(expected, part2(input));
        }
    }

    #[test]
    fn part2_real() {
        let input = include_str!("../inputs/real/day03.txt");
        assert_eq!(1696, part2(input));
    }
}
