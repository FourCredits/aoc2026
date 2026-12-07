use std::{
    collections::{BTreeMap, BTreeSet},
    io,
};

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

fn part2(connections: &BTreeMap<i32, Vec<i32>>) -> (i32, i32) {
    part2_custom(connections, 2026, ((47, 30), (29, 59), (56, 35)))
}

fn part2_custom(
    connections: &BTreeMap<i32, Vec<i32>>,
    target_id: i32,
    positions: ((i32, i32), (i32, i32), (i32, i32)),
) -> (i32, i32) {
    let grid = create_light_grid(connections);
    correct_orientation(&grid, target_id, positions)
}

fn correct_orientation(
    grid: &BTreeMap<i32, (i32, i32)>,
    target_id: i32,
    positions: ((i32, i32), (i32, i32), (i32, i32)),
) -> (i32, i32) {
    let fs: [fn((i32, i32)) -> (i32, i32); 4] = [
        |pos| pos,
        |(x, y)| (0 - x, y),
        |(x, y)| (x, 0 - y),
        |(x, y)| (0 - x, 0 - y),
    ];
    let ids = (1, 2, 3);
    let positions_wrong = (grid[&ids.0], grid[&ids.1], grid[&ids.2]);
    for f in fs {
        let (flipped_x, flipped_y) = f(positions_wrong.0);
        let (del_x, del_y) = (positions.0 .0 - flipped_x, positions.0 .1 - flipped_y);
        let transform = |pos| {
            let (x, y) = f(pos);
            (x + del_x, y + del_y)
        };
        if transform(positions_wrong.1) == positions.1
            && transform(positions_wrong.2) == positions.2
        {
            return transform(grid[&target_id]);
        }
    }
    unreachable!("couldn't find suitable transform");
}

fn create_light_grid(connections: &BTreeMap<i32, Vec<i32>>) -> BTreeMap<i32, (i32, i32)> {
    let (starting_corner, neighbours) = connections
        .iter()
        .find(|kv| kv.1.len() == 2)
        .expect("can't find corner");
    let mut grid = BTreeMap::from([
        (*starting_corner, (0, 0)),
        (neighbours[0], (1, 0)),
        (neighbours[1], (0, 1)),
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
                    (0, y) => (0, y + 1),
                    (x, 0) => (x + 1, 0),
                    _ => unreachable!("corner position not at the corner"),
                },
                [parent1, parent2] => {
                    let (x1, y1) = grid[parent1];
                    let (x2, y2) = grid[parent2];
                    (x1.max(x2), y1.max(y2))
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
        let result = part2_custom(&parse(input).unwrap(), 7, ((11, 20), (10, 22), (12, 20)));
        assert_eq!(result, (12, 22));
    }

    #[test]
    fn part2_real() {
        let input = include_str!("../inputs/real/day06.txt");
        let result = part2(&parse(input).unwrap());
        assert_eq!(result, (43, 38));
    }
}
