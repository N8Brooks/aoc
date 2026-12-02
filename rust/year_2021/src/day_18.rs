use std::{iter::Sum, ops::Add, str::FromStr};

use arrayvec::ArrayVec;
use itertools::Itertools as _;

pub fn part_1(input: &str) -> u16 {
    input
        .lines()
        .map(|line| line.parse::<Number>().unwrap())
        .sum::<Number>()
        .magnitude()
}

pub fn part_2(input: &str) -> u16 {
    let numbers = input
        .lines()
        .map(|line| line.parse::<Number>().unwrap())
        .collect_vec();

    numbers
        .iter()
        .array_combinations()
        .flat_map(|[a, b]| [[a, b], [b, a]])
        .map(|[a, b]| (a.clone() + b).magnitude())
        .max()
        .unwrap()
}

#[derive(Clone)]
struct Number(ArrayVec<([u8; 2], u16), 32>);

impl FromStr for Number {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let [mut l, mut r] = [0, 0];

        let v = s
            .bytes()
            .filter_map(|b| match b {
                b'[' => {
                    l += 1;
                    None
                }
                b']' => {
                    r -= 1;
                    None
                }
                b',' => {
                    l -= 1;
                    r += 1;
                    None
                }
                b'0'..=b'9' => Some(Ok(([l, r], u16::from(b - b'0')))),
                _ => Some(Err("invalid character")),
            })
            .try_collect()?;

        Ok(Self(v))
    }
}

impl Add<&Number> for Number {
    type Output = Self;

    fn add(mut self, rhs: &Number) -> Self::Output {
        self.0.iter_mut().for_each(|([l, _], _)| *l += 1);

        self.0
            .extend(rhs.0.iter().map(|&([l, r], v)| ([l, r + 1], v)));

        while self.explode() || self.split() {}

        self
    }
}

impl Add for Number {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self + &rhs
    }
}

impl Sum for Number {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.reduce(Add::add).unwrap()
    }
}

impl Number {
    fn explode(&mut self) -> bool {
        let Some(i) = self
            .0
            .array_windows()
            .position(|&[([l1, r1], _), ([l2, r2], _)]| {
                l1 + r1 > 4 && l1 == l2 + 1 && r1 + 1 == r2
            })
        else {
            return false;
        };

        let ([_, r], a) = self.0[i];
        let ([l, _], b) = self.0[i + 1];

        if let Some(node) = self.0.get_mut(i.wrapping_sub(1)) {
            node.1 += a;
        }

        if let Some(node) = self.0.get_mut(i + 2) {
            node.1 += b;
        }

        self.0[i] = ([l, r], 0);
        self.0.remove(i + 1);

        true
    }

    fn split(&mut self) -> bool {
        let Some(i) = self.0.iter().position(|&(_, v)| v >= 10) else {
            return false;
        };

        let ([l, r], v) = self.0[i];

        self.0[i] = ([l + 1, r], v / 2);
        self.0.insert(i + 1, ([l, r + 1], v.div_ceil(2)));

        true
    }

    fn magnitude(&self) -> u16 {
        const POW3: [u16; 5] = [1, 3, 9, 27, 81];
        self.0
            .iter()
            .map(|&([l, r], v)| (POW3[l as usize] * v) << r)
            .sum()
    }
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const EXAMPLE: &str = "[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]
[[[5,[2,8]],4],[5,[[9,9],0]]]
[6,[[[6,2],[5,6]],[[7,6],[4,7]]]]
[[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]
[[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]
[[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]
[[[[5,4],[7,7]],8],[[8,3],8]]
[[9,3],[[9,9],[6,[4,9]]]]
[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]
[[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]";

    const INPUT: &str = include_str!("../test_data/day_18.txt");

    #[test_case(EXAMPLE => 4140)]
    #[test_case(INPUT => 3816)]
    fn part_1(input: &str) -> u16 {
        super::part_1(input)
    }

    #[test_case(EXAMPLE => 3993)]
    #[test_case(INPUT => 4819)]
    fn part_2(input: &str) -> u16 {
        super::part_2(input)
    }
}
