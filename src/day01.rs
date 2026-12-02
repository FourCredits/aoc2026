use std::{collections::HashMap, io};

pub fn day01() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day01.txt")?;
    let parsed_input = parse(&input).map_err(io::Error::other)?;
    println!("Day 01 part 1: {}", part1(&parsed_input));
    println!("Day 01 part 2: {}", part2(&parsed_input));
    Ok(())
}

fn parse(input: &str) -> Result<Vec<u32>, std::num::ParseIntError> {
    input.trim().split("\n").map(str::parse).collect()
}

fn part1(ids: &[u32]) -> u32 {
    let mut frequencies: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        *frequencies.entry(*id).or_default() += 1;
    }
    let mut unique_ids: Vec<_> = frequencies.keys().copied().collect();
    unique_ids.sort_by_key(|k| frequencies[k]);
    unique_ids[unique_ids.len() - 3..].iter().product()
}

fn part2(ids: &[u32]) -> u32 {
    let mut frequencies: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        *frequencies.entry(*id).or_default() += 1;
    }
    let mut unique_ids: Vec<_> = frequencies.keys().copied().collect();
    unique_ids.sort_by_key(|k| frequencies[k]);
    unique_ids[..3].iter().product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_practice() {
        let input = include_str!("../inputs/practice/day01.txt");
        let parsed = parse(input).unwrap();
        assert_eq!(186276, part1(&parsed));
    }

    #[test]
    fn part1_real() {
        let input = include_str!("../inputs/real/day01.txt");
        let parsed = parse(input).unwrap();
        assert_eq!(225441216, part1(&parsed));
    }

    #[test]
    fn part2_practice() {
        let input = include_str!("../inputs/practice/day01.txt");
        let parsed = parse(input).unwrap();
        assert_eq!(193050, part2(&parsed));
    }

    #[test]
    fn part2_real() {
        let input = include_str!("../inputs/real/day01.txt");
        let parsed = parse(input).unwrap();
        assert_eq!(62025920, part2(&parsed));
    }
}
