use std::collections::HashMap;
use std::hash::Hash;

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
