use std::io;

use crate::utils::split_twice;

pub fn day08() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day08.txt")?;
    let parsed = parse(&input).ok_or_else(|| io::Error::other("failed to parse"))?;
    println!("Day 08 part 1: {}", part1(parsed));
    // println!("Day 08 part 2: {:?}", part2(&parsed));
    Ok(())
}

fn parse(input: &str) -> Option<(&str, usize, usize)> {
    let (seed, start, length) = split_twice(input.trim(), "\n", "\n")?;
    let seed = seed.strip_prefix("Seed: ")?;
    let start = start
        .strip_prefix("Password start: ")?
        .parse::<usize>()
        .ok()?;
    let length = length
        .strip_prefix("Password length: ")?
        .parse::<usize>()
        .ok()?;
    Some((seed, start, length))
}

fn part1((seed, start, length): (&str, usize, usize)) -> String {
    let mut password = seed.as_bytes().to_owned();
    let target_length = start + length;
    let mut step_number = 0;
    while password.len() <= target_length {
        step(step_number, &mut password);
        step_number += 1;
    }
    std::str::from_utf8(&password[start - 1..target_length - 1])
        .unwrap()
        .to_owned()
}

fn step(step: usize, password: &mut Vec<u8>) {
    for pos in (step..step + 1 + step).rev() {
        password.push(password[pos]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let input = include_str!("../inputs/practice/day08.txt");
        assert_eq!(parse(input), Some(("abcde", 60, 8)));
    }

    #[test]
    fn part1_practice() {
        let input = include_str!("../inputs/practice/day08.txt");
        assert_eq!(part1(parse(input).unwrap()), "dceacbed".to_owned());
    }

    #[test]
    fn part1_real() {
        let input = include_str!("../inputs/real/day08.txt");
        assert_eq!(part1(parse(input).unwrap()), "tpnvcjwbjtbvcjtp".to_owned());
    }
}
