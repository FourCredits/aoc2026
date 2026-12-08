use std::{collections::HashMap, io};

use crate::p2::P2;

pub fn day07() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day07.txt")?;
    let parsed = parse(&input).ok_or_else(|| io::Error::other("failed to parse"))?;
    println!("Day 07 part 1: {}", part1(&parsed));
    // println!("Day 07 part 2: {}", part2(&parsed));
    Ok(())
}

fn parse<'a>(input: &'a str) -> Option<HashMap<&'a str, Location<'a>>> {
    input.trim().lines().map(parse_line).collect()
}

fn parse_line<'a>(line: &'a str) -> Option<(&'a str, Location<'a>)> {
    let result = if let Some((name, literal_position)) = line.split_once(" is at ") {
        let position = parse_coordinates(literal_position)?;
        (name, Location::Literal(position))
    } else if let Some((name, offset, dependent)) = split_twice(line, " is ", " from ") {
        let offset = parse_coordinates(offset)?;
        (name, Location::Relative(offset, dependent))
    } else if let Some((name, dep1, dep2)) = split_twice(line, " is between ", " and ") {
        (name, Location::Between(dep1, dep2))
    } else {
        unreachable!("unrecognised pattern: {line}")
    };
    Some(result)
}

fn split_twice<'a, 'b>(
    input: &'a str,
    pat1: &'b str,
    pat2: &'b str,
) -> Option<(&'a str, &'a str, &'a str)> {
    let (part1, part2_and_3) = input.split_once(pat1)?;
    let (part2, part3) = part2_and_3.split_once(pat2)?;
    Some((part1, part2, part3))
}

fn parse_coordinates(input: &str) -> Option<P2> {
    input
        .split_once(',')
        .and_then(|(x, y)| Some(P2(x.parse::<i32>().ok()?, y.parse::<i32>().ok()?)))
}

fn part1(locations: &HashMap<&str, Location>) -> P2 {
    evaluate(locations, "SHOVEL")
}

fn evaluate(locations: &HashMap<&str, Location>, target: &str) -> P2 {
    match locations[target] {
        Location::Literal(position) => position,
        Location::Relative(offset, dependent) => evaluate(locations, dependent) + offset,
        Location::Between(dep1, dep2) => {
            (evaluate(locations, dep1) + evaluate(locations, dep2)) / 2
        }
    }
}

enum Location<'a> {
    Literal(P2),
    Relative(P2, &'a str),
    Between(&'a str, &'a str),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_practice() {
        let input = include_str!("../inputs/practice/day07.txt");
        assert_eq!(part1(&parse(input).unwrap()), P2(10185, 13797))
    }

    #[test]
    fn part1_real() {
        let input = include_str!("../inputs/real/day07.txt");
        assert_eq!(part1(&parse(input).unwrap()), P2(11063, 10112))
    }
}
