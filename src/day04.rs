use std::{collections::HashSet, io};

pub fn day04() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day04.txt")?;
    println!("Day 04 part 1: {}", part1(&input));
    // println!("Day 04 part 2: {}", part2(&input));
    Ok(())
}
fn part1(barcode_list: &str) -> usize {
    barcode_list
        .trim()
        .lines()
        .map(|barcode| {
            let chars: Vec<_> = barcode.chars().collect();
            (1..chars.len())
                .find(|n| can_reprint(&chars, *n))
                .unwrap_or(chars.len()) // you can always reproduce a barcode from its full text
        })
        .sum()
}

fn can_reprint(barcode: &[char], num_instructions: usize) -> bool {
    (0..num_instructions).all(|offset| {
        let contained: HashSet<char> = barcode
            .iter()
            .skip(offset)
            .step_by(num_instructions)
            .copied()
            .collect();

        contained.len() == 1 || (contained.len() == 2 && contained.contains(&'?'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_practice() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(16, part1(input));
    }

    #[test]
    fn part1_real() {
        let input = include_str!("../inputs/real/day04.txt");
        assert_eq!(part1(input), 8117);
    }
}
