use std::{collections::HashSet, io};

pub fn day03() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day03.txt")?;
    println!("Day 02 part 1: {}", part1(&input));
    // println!("Day 02 part 2: {}", part2(&input));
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
}
