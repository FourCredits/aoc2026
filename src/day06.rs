use std::{
    collections::{HashMap, HashSet},
    io,
};

pub fn day06() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day05.txt")?;
    let parsed = parse(&input).ok_or_else(|| io::Error::other("couldn't parse"))?;
    println!("Day 05 part 1: {}", part1(&parsed));
    // println!("Day 05 part 2: {}", part2(&input));
    Ok(())
}

fn parse(input: &str) -> Option<Vec<(u32, Vec<u32>)>> {
    input.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<(u32, Vec<u32>)> {
    let (id, connections) = line.split_once('-')?;
    let neighbours = connections.split(',').map(|c| c.parse().ok()).collect();
    id.parse().ok().zip(neighbours)
}

fn part1(input: &[(u32, Vec<u32>)]) -> u32 {
    let mut connections: HashMap<u32, Vec<u32>> = HashMap::new();
    for (id1, neighbours) in input {
        for id2 in neighbours {
            connections.entry(*id1).or_default().push(*id2);
            connections.entry(*id2).or_default().push(*id1);
        }
    }
    let mut layer: HashSet<_> = connections
        .iter()
        .filter_map(|kv| matches!(kv.1.len(), 2 | 3).then_some(kv.0))
        .copied()
        .collect();
    let mut visited: HashSet<u32> = HashSet::new();
    while layer.len() > 1 {
        visited.extend(layer.iter());
        layer = layer
            .iter()
            .flat_map(|id| connections[id].iter())
            .filter(|next| !visited.contains(next))
            .copied()
            .collect();
    }
    *layer.iter().next().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_practice() {
        let input = include_str!("../inputs/practice/day06.txt");
        assert_eq!(part1(&parse(input).unwrap()), 6);
    }

    #[test]
    fn part1_real() {
        let input = include_str!("../inputs/real/day06.txt");
        assert_eq!(part1(&parse(input).unwrap()), 1538);
    }
}
