use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    io,
};

use crate::{p2::P2, utils::grid_wise};

pub fn day10() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day10.txt")?;
    println!("Day 10 part 1: {}", part1(&input));
    println!("Day 10 part 2: {}", part2(&input));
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

fn part2(input: &str) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(solve_group_broadcast_mode)
        .product()
}

#[derive(PartialEq, Eq)]
struct State {
    robots: Vec<P2>,
    distance: usize,
    cost: i32,
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &State) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &State) -> Ordering {
        // note the flip, because BinaryHeap is a *max* heap
        other
            .distance
            .cmp(&self.distance)
            .then(other.cost.cmp(&self.cost))
    }
}

fn taxicab_distance(x: P2, y: P2) -> i32 {
    let diff = x - y;
    diff.0.abs() + diff.1.abs()
}

fn solve_group_broadcast_mode(group: &str) -> usize {
    let map: HashMap<P2, char> = grid_wise(group).collect();
    let robots_start: Vec<P2> = map
        .iter()
        .filter_map(|(&pos, &c)| (c == '@').then_some(pos))
        .collect();
    let shelters: Vec<P2> = robots_start
        .iter()
        .map(|&pos| {
            map.iter()
                .filter_map(|(&pos, &c)| (c == 'S').then_some(pos))
                .min_by(|&x, &y| taxicab_distance(x, pos).cmp(&taxicab_distance(y, pos)))
                .unwrap()
        })
        .collect();
    let make_state = |robots: Vec<P2>, distance: usize| {
        let cost = robots
            .iter()
            .zip(shelters.iter())
            .map(|(&robot, &shelter)| taxicab_distance(robot, shelter))
            .sum();
        State {
            robots,
            distance,
            cost,
        }
    };
    let mut visited = HashSet::from([robots_start.clone()]);
    let mut to_visit = BinaryHeap::from([make_state(robots_start, 0)]);
    while let Some(state) = to_visit.pop() {
        if state.robots.iter().all(|p| map[p] == 'S') {
            return state.distance;
        }
        let next = [P2(-1, 0), P2(1, 0), P2(0, -1), P2(0, 1)]
            .into_iter()
            .map(|direction| move_robots(&map, &state.robots, direction))
            .filter(|new_positions| visited.insert(new_positions.clone()))
            .map(|robots| make_state(robots, state.distance + 1));
        to_visit.extend(next);
    }
    panic!("No route found!") as usize
}

fn move_robots<'a>(
    map: &HashMap<P2, char>,
    robots: impl IntoIterator<Item = &'a P2>,
    d: P2,
) -> Vec<P2> {
    robots.into_iter().map(|r| move_robot(map, *r, d)).collect()
}

fn move_robot(map: &HashMap<P2, char>, robot: P2, direction: P2) -> P2 {
    let new_pos = robot + direction;
    if map[&new_pos] == '#' {
        robot
    } else {
        new_pos
    }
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

    #[test]
    fn part2_practice() {
        let input = include_str!("../inputs/practice/day10.txt");
        assert_eq!(part2(input), 11424);
    }

    #[test]
    fn part2_real() {
        let input = include_str!("../inputs/real/day10.txt");
        assert_eq!(part2(input), 0);
    }
}
