use std::{
    collections::{HashMap, HashSet, VecDeque},
    io,
};

use crate::{p2::P2, utils::grid_wise};

pub fn day10() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day10.txt")?;
    println!("Day 10 part 1: {}", part1(&input));
    // println!("Day 10 part 2: {}", part2(&input));
    Ok(())
}

fn part1(input: &str) -> usize {
    input.trim().split("\n\n").map(solve_group).product()
}

fn solve_group(group: &str) -> usize {
    let map: HashMap<P2, char> = grid_wise(group).collect();
    map.iter()
        .filter_map(|(pos, c)| (*c == '@').then_some(*pos))
        .map(|robot| move_to_shelter(&map, robot).expect(&format!("{robot}")))
        .sum::<usize>()
}

// classic bfs
fn move_to_shelter(map: &HashMap<P2, char>, start_position: P2) -> Option<usize> {
    let mut visited = HashSet::from([start_position]);
    let mut to_visit = VecDeque::from([(start_position, 0)]);
    while let Some((pos, distance)) = to_visit.pop_front() {
        if map[&pos] == 'S' {
            return Some(distance);
        }
        let next = pos
            .taxicab_neighbours()
            .into_iter()
            .filter(|&neighbour| map[&neighbour] != '#' && visited.insert(neighbour))
            .map(|neighbour| (neighbour, distance + 1));
        to_visit.extend(next);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_practice() {
        let input = include_str!("../inputs/practice/day10.txt");
        assert_eq!(part1(input), 48384);
    }

    #[test]
    fn part1_real() {
        let input = include_str!("../inputs/real/day10.txt");
        assert_eq!(part1(input), 40356020224);
    }
}
