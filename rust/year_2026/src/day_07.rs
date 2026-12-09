use std::collections::BTreeMap;

use hashbrown::{
    HashMap,
    hash_map::Entry::{Occupied, Vacant},
};
use num::Integer as _;

type Point = [i64; 2];
type Terms<'a> = BTreeMap<&'a str, i64>;
type Equation<'a> = (Terms<'a>, Point);
type Pivot<'a> = (i64, Equation<'a>);

pub fn part_1(input: &str) -> String {
    find_location(input, "SHOVEL")
}

pub fn part_2(input: &str) -> String {
    find_location(input, "X")
}

fn find_location(input: &str, target: &str) -> String {
    let [x, y] = input.lines().map(parse_equation).solve_for(target);
    format!("{x},{y}")
}

fn parse_equation(line: &str) -> Equation<'_> {
    let (name, instruction) = line.split_once(" is ").unwrap();

    if let Some(point) = instruction.strip_prefix("at ") {
        let lhs = Terms::from([(name, 1)]);
        let (x, y) = point.split_once(',').unwrap();
        let rhs = [x, y].map(|s| s.parse().unwrap());
        (lhs, rhs)
    } else if let Some((offset, from)) = instruction.split_once(" from ") {
        let lhs = Terms::from([(name, 1), (from, -1)]);
        let (x, y) = offset.split_once(',').unwrap();
        let rhs = [x, y].map(|s| s.parse().unwrap());
        (lhs, rhs)
    } else if let Some(pair) = instruction.strip_prefix("between ") {
        let (a, b) = pair.split_once(" and ").unwrap();
        let lhs = Terms::from([(name, 2), (a, -1), (b, -1)]);
        let rhs = [0; 2];
        (lhs, rhs)
    } else {
        unreachable!()
    }
}

trait EquationIteratorExt<'a>: Iterator<Item = Equation<'a>> + Sized {
    fn solve_for(self, target: &str) -> Point {
        let mut pivots = HashMap::<&str, Pivot<'a>>::new();

        'equations: for (mut lhs, mut rhs) in self {
            while let Some(pivot) = lhs.keys().copied().find(|&v| v != target) {
                let a = lhs.remove(pivot).unwrap();

                let entry = match pivots.entry(pivot) {
                    Vacant(entry) => {
                        entry.insert((a, (lhs, rhs)));
                        continue 'equations;
                    }
                    Occupied(entry) => entry,
                };

                let &(b, (ref pivot_lhs, ref pivot_rhs)) = entry.get();

                let gcd = a.gcd(&b);
                let (a, b) = (a / gcd, b / gcd);

                if b != 1 {
                    for coeff in lhs.values_mut().chain(&mut rhs) {
                        *coeff *= b;
                    }
                }

                for (&name, &coeff) in pivot_lhs {
                    let term = lhs.entry(name).or_default();
                    *term -= a * coeff;

                    if *term == 0 {
                        lhs.remove(name);
                    }
                }

                for (x, &y) in rhs.iter_mut().zip(pivot_rhs) {
                    *x -= a * y;
                }
            }

            if let Some(coeff) = lhs.remove(target) {
                return rhs.map(|v| {
                    assert_eq!(v % coeff, 0);
                    v / coeff
                });
            }

            assert_eq!(rhs, [0; 2]);
        }

        panic!("target cannot be uniquely determined")
    }
}

impl<'a, I: Iterator<Item = Equation<'a>>> EquationIteratorExt<'a> for I {}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    const INPUT: &str = include_str!("../test_data/day_07.txt");

    #[test_case(EXAMPLE => "10185,13797")]
    #[test_case(INPUT => "19811,18879")]
    fn part_1(input: &str) -> String {
        super::part_1(input)
    }

    #[test_case(INPUT => "16335,17193")]
    fn part_2(input: &str) -> String {
        super::part_2(input)
    }
}
