use std::{ascii::Char, iter::successors, ops::Range};

use itertools::Itertools as _;

pub fn part_1(input: &str) -> String {
    password(input, 0)
}

pub fn part_2(input: &str) -> String {
    password(input, 100_000_000_000_000)
}

fn password(input: &str, offset: usize) -> String {
    let (seed, range) = parse_input(input, offset);
    range.map(|i| get_letter(seed, i)).collect()
}

fn parse_input(input: &str, offset: usize) -> (&[Char], Range<usize>) {
    let (seed, start, length) = input
        .lines()
        .map(|line| line.rsplit_once(' ').unwrap().1)
        .collect_tuple()
        .unwrap();

    let start = start.parse::<usize>().unwrap() + offset - 1;
    let end = start + length.parse::<usize>().unwrap();

    (seed.as_ascii().unwrap(), start..end)
}

fn get_letter(seed: &[Char], i: usize) -> Char {
    successors(Some(i), |&i| {
        let n = i.checked_sub(seed.len())?;
        let k = ((8 * n + 1).isqrt() - 1) / 2;
        Some(k * (k + 5) / 2 - n)
    })
    .find_map(|i| seed.get(i).copied())
    .unwrap()
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const INPUT: &str = include_str!("../test_data/day_08.txt");

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test_case(EXAMPLE => "dceacbed")]
    #[test_case(INPUT => "tbqvkptbqjfqvftb")]
    fn part_1(input: &str) -> String {
        super::part_1(input)
    }

    #[test_case(EXAMPLE => "edebcaac")]
    #[test_case(INPUT => "fkpttfvqjfkpqbqj")]
    fn part_2(input: &str) -> String {
        super::part_2(input)
    }
}
