use std::{
    iter::{self, once, successors},
    mem,
    str::FromStr,
};

use itertools::Itertools as _;

use self::Button::*;

pub fn part_1(input: &str) -> usize {
    let buttons = parse_buttons(input);
    let mut unseen = [true; 1_000];
    once(0)
        .flat_map(|time| buttons.iter().map(move |button| button.apply(time)))
        .flat_map(|time| buttons.iter().map(move |button| button.apply(time)))
        .flat_map(|time| buttons.iter().map(move |button| button.apply(time)))
        .filter(|&time| mem::take(&mut unseen[time]))
        .sum()
}

pub fn part_2(input: &str) -> usize {
    let buttons = parse_buttons(input);
    let mut unseen = [true; 10_000];
    let mut stack = vec![0];

    unseen[0] = false;

    iter::from_fn(|| {
        stack.pop().inspect(|&time| {
            buttons
                .iter()
                .map(|button| button.apply(time))
                .filter(|&next| unseen.get_mut(next).is_some_and(mem::take))
                .collect_into(&mut stack);
        })
    })
    .sum()
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split(' ')
        .map(Button::from_str)
        .try_collect()
        .unwrap()
}

#[derive(Debug)]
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
        let Some(rest) = s.strip_circumfix('[', ']') else {
            return Err("missing brackets");
        };
        Ok(if rest == "oct" {
            Octal
        } else if rest == "bksp" {
            Backspace
        } else if let Some(rest) = rest.strip_prefix('*') {
            Multiply(rest.parse().map_err(|_| "invalid multiply")?)
        } else if let Some(rest) = rest.strip_prefix('/') {
            Divide(rest.parse().map_err(|_| "invalid divide")?)
        } else if let Some((a, b)) = rest.split_once("->") {
            let a = a.parse().map_err(|_| "invalid from")?;
            let b = b.parse().map_err(|_| "invalid to")?;
            Replace(a, b)
        } else {
            Append(rest.parse().map_err(|_| "invalid append")?)
        })
    }
}

impl Button {
    fn apply(&self, time: usize) -> usize {
        match *self {
            Append(digit) => time * 10 + digit,
            Multiply(factor) => time * factor,
            Divide(divisor) => time / divisor,
            Replace(from, to) => time
                .digits(10)
                .map(|d| if d == from { to } else { d })
                .undigits(10),
            Octal => time.digits(8).undigits(10),
            Backspace => time / 10,
        }
    }
}

pub trait UsizeExt {
    fn digits(self, radix: usize) -> impl Iterator<Item = usize>;
}

impl UsizeExt for usize {
    fn digits(self, radix: usize) -> impl Iterator<Item = usize> {
        use std::num::NonZeroUsize as NZ;
        assert!(radix >= 2, "radix must be at least 2");
        let divisor = radix.pow(self.checked_ilog(radix).unwrap_or_default());
        successors(NZ::new(divisor), move |&d| NZ::new(d.get() / radix))
            .map(move |d| self / d % radix)
    }
}

pub trait DigitIteratorExt: Iterator<Item = usize> + Sized {
    fn undigits(self, radix: usize) -> usize {
        assert!(radix >= 2, "radix must be at least 2");
        self.fold(0, |acc, digit| acc * radix + digit)
    }
}

impl<I: Iterator<Item = usize>> DigitIteratorExt for I {}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const INPUT: &str = include_str!("../test_data/day_05.txt");

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test_case(EXAMPLE => 4268)]
    #[test_case(INPUT => 29137)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    #[test_case(EXAMPLE => 35332647)]
    #[test_case(INPUT => 39690633)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
