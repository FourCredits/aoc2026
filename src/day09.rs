use std::{collections::HashMap, io};

use crate::{p2::P2, utils::grid_wise};

pub fn day09() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day09.txt")?;
    println!("Day 09 part 1: {}", part1(&input));
    // println!("Day 09 part 2: {}", part2(&input));
    Ok(())
}

fn part1(input: &str) -> usize {
    let mut mainboard: HashMap<P2, char> = grid_wise(input).collect();
    let mut changes_to_make = true;
    while changes_to_make {
        changes_to_make = step(&mut mainboard);
    }
    calculate_cost(&mainboard)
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
}
