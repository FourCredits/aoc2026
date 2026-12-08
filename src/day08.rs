use std::{collections::HashMap, io};

use crate::utils::split_twice;

pub fn day08() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day08.txt")?;
    let parsed = parse(&input).ok_or_else(|| io::Error::other("failed to parse"))?;
    println!("Day 08 part 1: {}", part1(parsed));
    println!("Day 08 part 2: {:?}", part2(parsed));
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Input<'a> {
    seed: &'a [u8],
    start: usize,
    length: usize,
}

fn parse(input: &str) -> Option<Input<'_>> {
    let (seed, start, length) = split_twice(input.trim(), "\n", "\n")?;
    Some(Input {
        seed: seed.strip_prefix("Seed: ")?.as_bytes(),
        start: start
            .strip_prefix("Password start: ")?
            .parse::<usize>()
            .ok()?,
        length: length
            .strip_prefix("Password length: ")?
            .parse::<usize>()
            .ok()?,
    })
}

fn part1(input: Input) -> String {
    let mut password = input.seed.to_owned();
    let target_length = input.start + input.length;
    let mut step_number = 0;
    while password.len() <= target_length {
        step(step_number, &mut password);
        step_number += 1;
    }
    std::str::from_utf8(&password[input.start - 1..target_length - 1])
        .unwrap()
        .to_owned()
}

fn step(step: usize, password: &mut Vec<u8>) {
    for pos in (step..step + 1 + step).rev() {
        password.push(password[pos]);
    }
}

const START_MODIFIER: usize = 100_000_000_000_000;

fn part2(input: Input) -> String {
    solve(Input {
        start: input.start + START_MODIFIER,
        ..input
    })
}

fn solve(input: Input) -> String {
    let mut memo = HashMap::new();
    (input.start..input.start + input.length)
        .map(|pos| char::from(get_value_at_position(input.seed, pos, &mut memo)))
        .collect()
}

/*
There's a formula: y = (x * (x + 1)) / 2, which is a short form for the sum of numbers from 1 to n,
inclusive. If you take the sequence produced by plugging increasing integers as values of x, a
position in the password y places from the start of the seed has the same value as at position x.
If a position doesn't fall exactly on one of the numbers in the sequence, you find the nearest
bigger value that is in the sequence, and add the difference between those numbers, and look up
that value.

That's a real headache to try and describe. I'll try and write code that describes that.
*/

fn get_value_at_position(seed: &[u8], position: usize, memo: &mut HashMap<usize, u8>) -> u8 {
    if let Some(result) = memo.get(&position) {
        return *result;
    }
    let result = if position - 1 < seed.len() {
        seed[position - 1]
    } else {
        let smaller_index = get_index_of_value_copied_from(position - seed.len());
        get_value_at_position(seed, smaller_index, memo)
    };
    memo.insert(position, result);
    result
}

fn get_index_of_value_copied_from(position: usize) -> usize {
    let f = position as f32;
    // y = (x * (x + 1)) / 2, expressed in terms of y to find the inverse
    let x = ((f * 8.0 + 1.0).sqrt() - 1.0) / 2.0;
    let x = x.ceil() as usize;
    let next_bigger_triangle_number = (x * (x + 1)) / 2;
    // next_bigger_triangle_number may be equal to position, in which case the result is just x
    x + (next_bigger_triangle_number - position)
}

#[cfg(test)]
mod tests {
    use super::*;

    static PRACTICE: &str = include_str!("../inputs/practice/day08.txt");
    static REAL: &str = include_str!("../inputs/real/day08.txt");

    #[test]
    fn parsing() {
        let expected = Input {
            seed: "abcde".as_bytes(),
            start: 60,
            length: 8,
        };
        assert_eq!(parse(PRACTICE), Some(expected));
    }

    #[test]
    fn part1_practice() {
        assert_eq!(part1(parse(PRACTICE).unwrap()), "dceacbed".to_owned());
    }

    #[test]
    fn part1_real() {
        assert_eq!(part1(parse(REAL).unwrap()), "tpnvcjwbjtbvcjtp".to_owned());
    }

    #[test]
    fn using_part2_to_solve_part1() {
        assert_eq!(solve(parse(PRACTICE).unwrap()), "dceacbed".to_owned());
        assert_eq!(solve(parse(REAL).unwrap()), "tpnvcjwbjtbvcjtp".to_owned());
    }

    #[test]
    fn part2_practice() {
        assert_eq!(part2(parse(PRACTICE).unwrap()), "edebcaac".to_owned());
    }

    #[test]
    fn part2_real() {
        assert_eq!(part2(parse(REAL).unwrap()), "vbtjwbpnjcjwbpnv".to_owned());
    }
}
