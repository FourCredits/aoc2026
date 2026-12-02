use std::collections::HashMap;
use std::hash::Hash;

pub fn frequencies<T: Hash + Eq>(values: impl Iterator<Item = T>) -> HashMap<T, u32> {
    let mut result = HashMap::new();
    for value in values {
        *result.entry(value).or_default() += 1;
    }
    result
}
