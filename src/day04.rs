use std::{collections::HashSet, io};

pub fn day04() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day04.txt")?;
    println!("Day 04 part 1: {}", part1(&input));
    println!("Day 04 part 2: {}", part2(&input));
    Ok(())
}
fn part1(barcode_list: &str) -> usize {
    barcode_list
        .trim()
        .lines()
        .map(|barcode| shortest_sequence_to_reproduce(barcode.as_bytes()))
        .sum()
}

fn part2(barcode_with_newlines: &str) -> usize {
    shortest_sequence_to_reproduce(barcode_with_newlines.replace("\n", "").as_bytes())
}

fn shortest_sequence_to_reproduce(barcode: &[u8]) -> usize {
    (1..barcode.len())
        .find(|n| can_reproduce(&barcode, *n))
        .unwrap_or(barcode.len()) // you can always reproduce a barcode from its full text
}

fn can_reproduce(barcode: &[u8], num_instructions: usize) -> bool {
    (0..num_instructions).all(|offset| {
        let contained: HashSet<u8> = barcode
            .iter()
            .skip(offset)
            .step_by(num_instructions)
            .copied()
            .collect();

        contained.len() == 1 || (contained.len() == 2 && contained.contains(&b'?'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    static REAL_INPUT: &str = include_str!("../inputs/real/day04.txt");

    #[test]
    fn part1_practice() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(16, part1(input));
    }

    #[test]
    fn part1_real() {
        assert_eq!(part1(REAL_INPUT), 8117);
    }

    #[test]
    fn part2_practice() {
        let input = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!(part2(input), 16);
    }

    #[test]
    fn part2_real() {
        assert_eq!(part2(REAL_INPUT), 1898);
    }
}
