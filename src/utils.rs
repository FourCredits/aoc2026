use std::collections::HashMap;
use std::hash::Hash;

use crate::p2::P2;

pub fn frequencies<T: Hash + Eq>(values: impl Iterator<Item = T>) -> HashMap<T, u32> {
    let mut result = HashMap::new();
    for value in values {
        *result.entry(value).or_default() += 1;
    }
    result
}

pub fn split_twice<'a, 'b>(
    input: &'a str,
    pat1: &'b str,
    pat2: &'b str,
) -> Option<(&'a str, &'a str, &'a str)> {
    let (part1, part2_and_3) = input.split_once(pat1)?;
    let (part2, part3) = part2_and_3.split_once(pat2)?;
    Some((part1, part2, part3))
}

pub fn grid_wise(input: &str) -> impl Iterator<Item = (P2, char)> {
    input.trim().lines().enumerate().flat_map(|(row, line)| {
        line.chars()
            .enumerate()
            .map(move |(col, c)| (P2(row as i32, col as i32), c))
    })
}
