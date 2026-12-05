use std::{collections::HashSet, io, str::FromStr};

pub fn day05() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/real/day05.txt")?;
    let parsed = parse(&input).map_err(io::Error::other)?;
    println!("Day 05 part 1: {}", part1(&parsed));
    println!("Day 05 part 2: {}", part2(&parsed));
    Ok(())
}

fn parse(input: &str) -> Result<Vec<Button>, &str> {
    input
        .split(&['[', ']', ' ', '\n'])
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect()
}

fn part1(buttons: &[Button]) -> usize {
    let reachable_numbers: HashSet<usize> = (1..=3)
        .flat_map(|n| combinations_of_length(n, buttons).into_iter())
        .map(|buttons| buttons.into_iter().fold(0, press_button))
        .collect();
    reachable_numbers.iter().sum()
}

fn part2(buttons: &[Button]) -> usize {
    let mut reachable_numbers: HashSet<usize> = HashSet::new();
    explore_combinations(0, buttons, &mut reachable_numbers);
    reachable_numbers.iter().sum()
}

fn explore_combinations(n: usize, buttons: &[Button], visited: &mut HashSet<usize>) {
    for button in buttons {
        let next = press_button(n, *button);
        if next < 10_000 && visited.insert(next) {
            explore_combinations(next, buttons, visited);
        }
    }
}

fn combinations_of_length(n: usize, buttons: &[Button]) -> Vec<Vec<Button>> {
    if n == 0 {
        return vec![vec![]];
    }

    let mut result = vec![];
    let combinations = combinations_of_length(n - 1, buttons);
    for combination in combinations {
        for button in buttons {
            let mut new = combination.clone();
            new.push(*button);
            result.push(new);
        }
    }
    result
}

fn press_button(state: usize, button: Button) -> usize {
    match button {
        Button::Append(n) => state * 10 + n,
        Button::Multiply(n) => state * n,
        Button::Divide(n) => state / n,
        Button::Replace(a, b) => replace(state, a, b),
        Button::Octal => as_number(&as_digits(state, 8)),
        Button::Backspace => state / 10,
    }
}

fn replace(state: usize, from: usize, to: usize) -> usize {
    let mut digits = as_digits(state, 10);
    for d in &mut digits {
        if *d == from {
            *d = to;
        }
    }
    as_number(&digits)
}

fn as_number(digits: &[usize]) -> usize {
    digits.iter().fold(0, |result, digit| result * 10 + digit)
}

fn as_digits(mut n: usize, base: usize) -> Vec<usize> {
    let mut digits = vec![];
    loop {
        digits.push(n % base);
        n = n / base;
        if n <= 0 {
            break;
        }
    }
    digits.reverse();
    digits
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "bksp" {
            Ok(Button::Backspace)
        } else if s == "oct" {
            Ok(Button::Octal)
        } else if let Some((a, b)) = s.split_once("->") {
            Ok(Button::Replace(parse_number(a)?, parse_number(b)?))
        } else if let Some(n) = s.strip_prefix('/') {
            Ok(Button::Divide(parse_number(n)?))
        } else if let Some(n) = s.strip_prefix('*') {
            Ok(Button::Multiply(parse_number(n)?))
        } else if let Ok(n) = parse_number(s) {
            Ok(Button::Append(n))
        } else {
            Err("couldn't parse instruction")
        }
    }
}

fn parse_number(s: &str) -> Result<usize, &'static str> {
    s.parse().map_err(|_| "couldn't parse number")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let expected: Vec<Button> = vec![
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(2),
            Button::Replace(1, 9),
            Button::Octal,
            Button::Backspace,
        ];
        assert_eq!(parse(input), Ok(expected));
    }

    #[test]
    fn combinations() {
        let input = [Button::Octal, Button::Backspace, Button::Append(5)];
        let result: Vec<Vec<Button>> = vec![
            vec![Button::Octal, Button::Octal, Button::Octal],
            vec![Button::Octal, Button::Octal, Button::Backspace],
            vec![Button::Octal, Button::Octal, Button::Append(5)],
            vec![Button::Octal, Button::Backspace, Button::Octal],
            vec![Button::Octal, Button::Backspace, Button::Backspace],
            vec![Button::Octal, Button::Backspace, Button::Append(5)],
            vec![Button::Octal, Button::Append(5), Button::Octal],
            vec![Button::Octal, Button::Append(5), Button::Backspace],
            vec![Button::Octal, Button::Append(5), Button::Append(5)],
            vec![Button::Backspace, Button::Octal, Button::Octal],
            vec![Button::Backspace, Button::Octal, Button::Backspace],
            vec![Button::Backspace, Button::Octal, Button::Append(5)],
            vec![Button::Backspace, Button::Backspace, Button::Octal],
            vec![Button::Backspace, Button::Backspace, Button::Backspace],
            vec![Button::Backspace, Button::Backspace, Button::Append(5)],
            vec![Button::Backspace, Button::Append(5), Button::Octal],
            vec![Button::Backspace, Button::Append(5), Button::Backspace],
            vec![Button::Backspace, Button::Append(5), Button::Append(5)],
            vec![Button::Append(5), Button::Octal, Button::Octal],
            vec![Button::Append(5), Button::Octal, Button::Backspace],
            vec![Button::Append(5), Button::Octal, Button::Append(5)],
            vec![Button::Append(5), Button::Backspace, Button::Octal],
            vec![Button::Append(5), Button::Backspace, Button::Backspace],
            vec![Button::Append(5), Button::Backspace, Button::Append(5)],
            vec![Button::Append(5), Button::Append(5), Button::Octal],
            vec![Button::Append(5), Button::Append(5), Button::Backspace],
            vec![Button::Append(5), Button::Append(5), Button::Append(5)],
        ];
        assert_eq!(combinations_of_length(3, &input), result);
    }

    #[test]
    fn as_digits_when_0() {
        assert_eq!(as_digits(0, 10), vec![0]);
    }

    #[test]
    fn part1_practice() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let parsed = parse(input).unwrap();
        assert_eq!(part1(&parsed), 4268);
    }

    #[test]
    fn part1_real() {
        let input = include_str!("../inputs/real/day05.txt");
        let parsed = parse(input).unwrap();
        assert_eq!(part1(&parsed), 17952);
    }

    #[test]
    fn part2_practice() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let parsed = parse(input).unwrap();
        assert_eq!(part2(&parsed), 35332647);
    }

    #[test]
    fn part2_real() {
        let input = include_str!("../inputs/real/day05.txt");
        let parsed = parse(input).unwrap();
        assert_eq!(part2(&parsed), 41269647);
    }
}
