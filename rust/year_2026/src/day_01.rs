use std::collections::HashMap;

use hashbrown::DefaultHashBuilder;
use itertools::Itertools as _;

pub fn part_1(input: &str) -> usize {
    parse_counts(input)
        .into_iter()
        .k_largest_by_key(3, |(_, count)| *count)
        .map(|(id, _)| id)
        .product()
}

pub fn part_2(input: &str) -> usize {
    parse_counts(input)
        .into_iter()
        .k_smallest_by_key(3, |(_, count)| *count)
        .map(|(id, _)| id)
        .product()
}

fn parse_counts(input: &str) -> HashMap<usize, usize, DefaultHashBuilder> {
    input
        .lines()
        .map(|line| line.parse().unwrap())
        .counts_with_hasher(DefaultHashBuilder::default())
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    const INPUT: &str = include_str!("../test_data/day_01.txt");

    #[test_case(EXAMPLE => 186276)]
    #[test_case(INPUT => 59343240)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    #[test_case(EXAMPLE => 193050)]
    #[test_case(INPUT => 305154080)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
