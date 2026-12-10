use std::{
    collections::{HashMap, HashSet},
    io,
};

use crate::{p2::P2, utils::grid_wise};

pub fn day09() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day09.txt")?;
    println!("Day 09 part 1: {}", part1(&input));
    println!("Day 09 part 2: {}", part2(&input));
    Ok(())
}

fn part1(input: &str) -> usize {
    let mut mainboard: HashMap<P2, char> = grid_wise(input).collect();
    progress_without_assumptions(&mut mainboard);
    calculate_cost(&mainboard)
}

fn part2(input: &str) -> usize {
    let mut mainboard: HashMap<P2, char> = grid_wise(input).collect();
    let mut assumption_stack = vec![];
    if !solve_completely(&mut mainboard, &mut assumption_stack, 0) {
        panic!("no solution found!");
    }
    calculate_cost(&mainboard)
}

fn solve_completely(
    mainboard: &mut HashMap<P2, char>,
    assumption_stack: &mut Vec<(P2, char)>,
    depth: usize,
) -> bool {
    progress_without_assumptions(mainboard);
    if contains_partial_loops(mainboard) {
        return false;
    }
    if let Some(pos) = mainboard
        .iter()
        .filter_map(|(pos, trace)| (*trace == '.').then_some(pos))
        .min_by(|p1, p2| p1.0.cmp(&p2.0).then(p1.1.cmp(&p2.1)))
        .copied()
    {
        let neighbours = pos.taxicab_neighbours().map(|p| mainboard.get(&p).copied());
        for new_trace in ['F', '7', 'L', 'J', '|', '-']
            .into_iter()
            .filter(|&t| can_place_trace_here(neighbours, t))
        {
            eprintln!("{depth}: assuming {pos} is {new_trace}");
            assumption_stack.push((pos, new_trace));
            let mainboard_backup = mainboard.clone();
            mainboard.insert(pos, new_trace);
            if solve_completely(mainboard, assumption_stack, depth + 1) {
                return true;
            }
            *mainboard = mainboard_backup;
            assumption_stack.pop();
        }
        false
    } else {
        true
    }
}

fn contains_partial_loops(mainboard: &HashMap<P2, char>) -> bool {
    let all_points = mainboard.values().filter(|&&t| t != '#').count();
    let mut visited: HashSet<P2> = HashSet::new();
    while let Some(&start_pos) = mainboard.iter().find_map(|(pos, trace)| {
        (*trace != '.' && *trace != '#' && !visited.contains(&pos)).then_some(pos)
    }) {
        let (is_loop, new_points) = find_loop(mainboard, start_pos);
        if is_loop {
            // if the loop's size is equal to all the points, then we're just done
            return new_points.len() != all_points;
        }
        visited.extend(new_points.iter());
    }
    false
}

fn find_loop(mainboard: &HashMap<P2, char>, start: P2) -> (bool, HashSet<P2>) {
    let mut visited = HashSet::new();
    let mut group = vec![(start, start)];
    visited.insert(start);
    while let Some((pos, prev)) = group.pop() {
        let [up, down, left, right] = pos.taxicab_neighbours();
        let neighbours = match mainboard[&pos] {
            'F' => [down, right],
            '7' => [down, left],
            'L' => [up, right],
            'J' => [up, left],
            '|' => [up, down],
            '-' => [left, right],
            _ => unreachable!(),
        };
        for neighbour in neighbours {
            if mainboard[&neighbour] != '.' && neighbour != prev {
                if visited.insert(neighbour) {
                    group.push((neighbour, pos));
                } else {
                    return (true, visited);
                }
            }
        }
    }
    (false, visited)
}

// yikes
fn can_place_trace_here([up, down, left, right]: [Option<char>; 4], trace: char) -> bool {
    matches!(
        (trace, up, down, left, right),
        (
            'F',
            None | Some('.' | '-' | 'L' | 'J'),
            Some('.' | '|' | 'L' | 'J'),
            None | Some('.' | '|' | '7' | 'J'),
            Some('.' | '-' | '7' | 'J'),
        ) | (
            '7',
            None | Some('.' | '-' | 'L' | 'J'),
            Some('.' | '|' | 'L' | 'J'),
            Some('.' | '-' | 'F' | 'L'),
            None | Some('.' | '|' | 'F' | 'L'),
        ) | (
            'L',
            Some('.' | '|' | 'F' | '7'),
            None | Some('.' | '-' | 'F' | '7'),
            None | Some('.' | '|' | '7' | 'J'),
            Some('.' | '-' | '7' | 'J'),
        ) | (
            'J',
            Some('.' | '|' | 'F' | '7'),
            None | Some('.' | '-' | 'F' | '7'),
            Some('.' | '-' | 'F' | 'L'),
            None | Some('.' | '|' | 'F' | 'L'),
        ) | (
            '|',
            Some('.' | '|' | 'F' | '7'),
            Some('.' | '|' | 'L' | 'J'),
            None | Some('.' | '|' | '7' | 'J'),
            None | Some('.' | '|' | 'F' | 'L'),
        ) | (
            '-',
            None | Some('.' | '-' | 'L' | 'J'),
            None | Some('.' | '-' | 'F' | '7'),
            Some('.' | '-' | 'F' | 'L'),
            Some('.' | '-' | '7' | 'J'),
        )
    )
}

fn progress_without_assumptions(mainboard: &mut HashMap<P2, char>) {
    let mut changes_to_make = true;
    while changes_to_make {
        changes_to_make = step(mainboard);
    }
}

fn step(mainboard: &mut HashMap<P2, char>) -> bool {
    let mut changes: Vec<(P2, char)> = vec![];
    for (pos, _) in mainboard.iter().filter(|(_, v)| **v == '.') {
        // in this interpretation of P2s, taxicab gives neighbours in the order of up, down, left,
        // right
        let neighbours = pos.taxicab_neighbours().map(|p| mainboard.get(&p).copied());
        if let Some(new_value) = find_new_value(neighbours) {
            changes.push((*pos, new_value));
        }
    }
    let any_changes = changes.len() > 0;
    mainboard.extend(changes.into_iter());
    any_changes
}

fn find_new_value([up, down, left, right]: [Option<char>; 4]) -> Option<char> {
    let from_above = match up {
        None | Some('#' | '-' | 'J' | 'L') => Some(false),
        Some('|' | 'F' | '7') => Some(true),
        Some('.') => None,
        _ => unreachable!(),
    };
    let from_below = match down {
        None | Some('#' | '-' | 'F' | '7') => Some(false),
        Some('|' | 'J' | 'L') => Some(true),
        Some('.') => None,
        _ => unreachable!(),
    };
    let from_left = match left {
        None | Some('#' | '|' | 'J' | '7') => Some(false),
        Some('-' | 'F' | 'L') => Some(true),
        Some('.') => None,
        _ => unreachable!(),
    };
    let from_right = match right {
        None | Some('#' | '|' | 'F' | 'L') => Some(false),
        Some('-' | 'J' | '7') => Some(true),
        Some('.') => None,
        _ => unreachable!(),
    };
    // you can fill in a value if you know two places the trace can go, or two places it *can't*
    // go
    match (from_above, from_below, from_left, from_right) {
        (Some(true), Some(true), _, _) | (_, _, Some(false), Some(false)) => Some('|'),
        (_, _, Some(true), Some(true)) | (Some(false), Some(false), _, _) => Some('-'),
        (_, Some(true), _, Some(true)) | (Some(false), _, Some(false), _) => Some('F'),
        (_, Some(true), Some(true), _) | (Some(false), _, _, Some(false)) => Some('7'),
        (Some(true), _, _, Some(true)) | (_, Some(false), Some(false), _) => Some('L'),
        (Some(true), _, Some(true), _) | (_, Some(false), _, Some(false)) => Some('J'),
        _ => None,
    }
}

fn calculate_cost(mainboard: &HashMap<P2, char>) -> usize {
    mainboard
        .iter()
        .filter(|(_, c)| !matches!(c, '#' | '.'))
        .map(|(&P2(row, col), trace)| {
            let base_time = match trace {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => unreachable!(),
            };
            let position_factor = 1 + row as usize + 1000 * col as usize;
            base_time * position_factor
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_practice_tiny() {
        let input = "F-7\n|#|\nL-J";
        assert_eq!(part1(input), 50104);
    }

    #[test]
    fn part1_practice() {
        let input = include_str!("../inputs/practice/day09.txt");
        assert_eq!(part1(input), 1853455);
    }

    #[test]
    fn part1_real() {
        let input = include_str!("../inputs/real/day09.txt");
        assert_eq!(part1(input), 8039704492);
    }

    #[test]
    fn part2_practice() {
        let input = include_str!("../inputs/practice/day09.txt");
        assert_eq!(part2(input), 2663193);
    }

    #[test]
    fn part2_real() {
        let input = include_str!("../inputs/real/day09.txt");
        assert_eq!(part2(input), 0);
    }
}
