use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};

use crate::p2::P2;

pub fn day06() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day05.txt")?;
    let parsed = parse(&input).ok_or_else(|| io::Error::other("couldn't parse"))?;
    println!("Day 05 part 1: {}", part1(&parsed));
    println!("Day 05 part 2: {:?}", part2(&parsed));
    Ok(())
}

fn parse(input: &str) -> Option<BTreeMap<i32, Vec<i32>>> {
    let mut result: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    for line in input.lines().map(parse_line) {
        let (id1, neighbours) = line?;
        for id2 in neighbours {
            result.entry(id1).or_default().push(id2);
            result.entry(id2).or_default().push(id1);
        }
    }
    Some(result)
}

fn parse_line(line: &str) -> Option<(i32, Vec<i32>)> {
    let (id, connections) = line.split_once('-')?;
    let neighbours = connections.split(',').map(|c| c.parse().ok()).collect();
    id.parse().ok().zip(neighbours)
}

fn part1(connections: &BTreeMap<i32, Vec<i32>>) -> i32 {
    let mut layer: BTreeSet<_> = connections
        .iter()
        .filter_map(|kv| matches!(kv.1.len(), 2 | 3).then_some(kv.0))
        .copied()
        .collect();
    let mut visited: BTreeSet<i32> = BTreeSet::new();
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

fn part2(connections: &BTreeMap<i32, Vec<i32>>) -> P2 {
    part2_custom(connections, 2026, (P2(47, 30), P2(29, 59), P2(56, 35)))
}

fn part2_custom(
    connections: &BTreeMap<i32, Vec<i32>>,
    target_id: i32,
    positions: (P2, P2, P2),
) -> P2 {
    let grid = create_light_grid(connections);
    let target_pos = grid[&target_id];
    let old_references = (grid[&1], grid[&2], grid[&3]);
    FLIP_FUNCTIONS
        .into_iter()
        .find_map(|f| try_flip(f, target_pos, old_references, positions))
        .expect("couldn't find suitable transform")
}

static FLIP_FUNCTIONS: [fn(P2) -> P2; 4] = [
    |pos| pos,
    |P2(x, y)| P2(0 - x, y),
    |P2(x, y)| P2(x, 0 - y),
    |P2(x, y)| P2(0 - x, 0 - y),
];

fn try_flip(
    f: impl Fn(P2) -> P2,
    target_pos: P2,
    old_references: (P2, P2, P2),
    references: (P2, P2, P2),
) -> Option<P2> {
    let flipped = f(old_references.0);
    let delta = references.0 - flipped;
    let transform = |pos| f(pos) + delta;
    if transform(old_references.1) == references.1 && transform(old_references.2) == references.2 {
        Some(transform(target_pos))
    } else {
        None
    }
}

fn create_light_grid(connections: &BTreeMap<i32, Vec<i32>>) -> BTreeMap<i32, P2> {
    let (starting_corner, neighbours) = connections
        .iter()
        .find(|kv| kv.1.len() == 2)
        .expect("can't find corner");
    let mut grid = BTreeMap::from([
        (*starting_corner, P2(0, 0)),
        (neighbours[0], P2(1, 0)),
        (neighbours[1], P2(0, 1)),
    ]);
    let mut wavefront = BTreeSet::from([neighbours[0], neighbours[1]]);
    let mut visited = BTreeSet::from([*starting_corner, neighbours[0], neighbours[1]]);
    while wavefront.len() > 0 {
        let mut new_wavefront = BTreeSet::new();
        for new_id in wavefront
            .iter()
            .flat_map(|p| connections[p].iter())
            .filter(|p| !visited.contains(p))
        {
            let parents: Vec<_> = connections[new_id]
                .iter()
                .filter(|p| wavefront.contains(p))
                .collect();
            let position = match &parents[..] {
                [single_parent] => match grid[single_parent] {
                    P2(0, y) => P2(0, y + 1),
                    P2(x, 0) => P2(x + 1, 0),
                    _ => unreachable!("corner position not at the corner"),
                },
                [parent1, parent2] => {
                    let P2(x1, y1) = grid[parent1];
                    let P2(x2, y2) = grid[parent2];
                    P2(x1.max(x2), y1.max(y2))
                }
                _ => unreachable!("new position with no parents"),
            };
            grid.insert(*new_id, position);
            new_wavefront.insert(*new_id);
        }
        visited.extend(new_wavefront.iter());
        wavefront = new_wavefront;
    }
    grid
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

    #[test]
    fn part2_practice() {
        let input = include_str!("../inputs/practice/day06.txt");
        let result = part2_custom(
            &parse(input).unwrap(),
            7,
            (P2(11, 20), P2(10, 22), P2(12, 20)),
        );
        assert_eq!(result, P2(12, 22));
    }

    #[test]
    fn part2_real() {
        let input = include_str!("../inputs/real/day06.txt");
        assert_eq!(part2(&parse(input).unwrap()), P2(43, 38));
    }
}
