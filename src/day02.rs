use std::io;

use crate::utils::frequencies;

pub fn day02() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day02.txt")?;
    println!("Day 02 part 1: {}", part1(&input));
    println!("Day 02 part 2: {}", part2(&input));
    Ok(())
}

fn part1(program: &str) -> i32 {
    program.trim().chars().map(lookup).fold(0, step)
}

fn part2(program: &str) -> i32 {
    let program = frequencies(program.trim().chars().map(lookup));
    // given we start on 'r' (0), the optimal strategy is to use all the 'r' instructions, then all
    // 'v's, and so on. for one color, all steps past the first are automatically maximal (6) jumps
    vec![0, 5, 4, 3, 2, 1]
        .into_iter()
        .filter_map(|k| program.get_key_value(&k))
        .fold(0, |total, (k, v)| step(total, *k) + 6 * (*v as i32 - 1))
}

fn lookup(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("{c}"),
    }
}

fn step(current_color: i32, target_color: i32) -> i32 {
    current_color + (target_color - (current_color % 6) - 1).rem_euclid(6) + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_practice() {
        assert_eq!(16, part1("obbvb"));
        assert_eq!(11, part1("roygbv"));
        assert_eq!(30, part1("vbgyor"));
        assert_eq!(35, part1("vvvvvv"));
    }

    #[test]
    fn part1_real() {
        assert_eq!(3337, part1(include_str!("../inputs/real/day02.txt")));
    }

    #[test]
    fn part2_practice() {
        assert_eq!(32, part2("rybryb"));
        assert_eq!(33, part2("vrvbvg"));
        assert_eq!(55, part2("groovyyoyo"));
        assert_eq!(103, part2("roygbvroygbvroygbv"));
    }

    #[test]
    fn part2_real() {
        assert_eq!(5539, part2(include_str!("../inputs/real/day02.txt")));
    }
}
