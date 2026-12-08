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
    solve(input)
}

fn part2(input: Input) -> String {
    solve(Input {
        start: input.start + 100_000_000_000_000,
        ..input
    })
}

fn solve(input: Input) -> String {
    let mut memo = HashMap::new();
    (input.start..input.start + input.length)
        .map(|pos| char::from(get_value_at_position(input.seed, pos, &mut memo)))
        .collect()
}

fn get_value_at_position(seed: &[u8], position: usize, memo: &mut HashMap<usize, u8>) -> u8 {
    if let Some(result) = memo.get(&position) {
        return *result;
    }
    // This whole thing works on one-based indexing
    let result = if position - 1 < seed.len() {
        seed[position - 1]
    } else {
        // If it is not part of the seed, then it is copied from earlier in the list. Get that
        // position, then look up that value (possibly recursively going even deeper)
        let copied_from = get_index_of_value_copied_from(position - seed.len());
        get_value_at_position(seed, copied_from, memo)
    };
    memo.insert(position, result);
    result
}

// Triangle numbers are numbers of the form t = (x * (x + 1)) / 2, where x is a real number.
// Positions that are a triangle number greater than the seed, copy their value from the position x.
// Positions that are *not* triangle numbers count backwards to the next triangle's copied position.
// As an example, 10 is a triangle number, with an x of 4. Therefore, 9, being 1 less than the 4th
// triangle number, copies its value from the position 4 + 1 = 5, and so on.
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
    fn part2_practice() {
        assert_eq!(part2(parse(PRACTICE).unwrap()), "edebcaac".to_owned());
    }

    #[test]
    fn part2_real() {
        assert_eq!(part2(parse(REAL).unwrap()), "vbtjwbpnjcjwbpnv".to_owned());
    }
}
