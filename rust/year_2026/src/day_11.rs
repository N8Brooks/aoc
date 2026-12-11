use std::{collections::BTreeMap, ops::Range, str::FromStr};

use self::{Condition::*, Operation::*};

const TARGET: i64 = 2026;

pub fn part_1(input: &str) -> i64 {
    parse(input).fold(TARGET, |acc, instr| instr.apply(acc))
}

pub fn part_2(input: &str) -> usize {
    let instructions: Vec<_> = parse(input).collect();

    let bound = instructions
        .iter()
        .map(|instr| instr.op.magnitude())
        .fold(TARGET, |acc, x| acc + x);

    let dist_0 = Distribution::from(-bound..bound + 1);
    instructions
        .into_iter()
        .fold(dist_0, |dist, instr| instr.apply_dist(dist))
        .count(TARGET)
}

fn parse(input: &str) -> impl Iterator<Item = Instruction> {
    input.lines().map(|line| line.parse().unwrap())
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    op: Operation,
    cond: Condition,
}

impl FromStr for Instruction {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (op, cond) = s
            .rsplit_once(" if ")
            .map_or((s, None), |(op, cond)| (op, Some(cond)));

        Ok(Self {
            op: op.parse()?,
            cond: cond.map(str::parse).transpose()?.unwrap_or(Always),
        })
    }
}

impl Instruction {
    fn apply(self, acc: i64) -> i64 {
        if self.cond.test(acc) {
            self.op.apply(acc)
        } else {
            acc
        }
    }

    fn apply_dist(self, dist: Distribution) -> Distribution {
        let (matched, unmatched) = self.cond.partition(dist);
        matched.transform(self.op) + unmatched
    }
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    /// acc + x
    Add(i64),
    /// x - acc
    Rsub(i64),
}

impl FromStr for Operation {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(x) = s.strip_prefix("acc = acc + ") {
            Ok(Add(x.parse().map_err(|_| "invalid operand")?))
        } else if let Some(x) = s.strip_circumfix("acc = ", " - acc") {
            Ok(Rsub(x.parse().map_err(|_| "invalid operand")?))
        } else {
            Err("invalid operation")
        }
    }
}

impl Operation {
    fn apply(self, acc: i64) -> i64 {
        match self {
            Add(x) => acc + x,
            Rsub(x) => x - acc,
        }
    }

    fn magnitude(self) -> i64 {
        match self {
            Add(x) | Rsub(x) => x.abs(),
        }
    }

    fn apply_delta(self, (p, delta): (i64, isize)) -> (i64, isize) {
        match self {
            Add(x) => (p + x, delta),
            Rsub(x) => (x - p + 1, -delta),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    Always,
    LessThan(i64),
    GreaterThan(i64),
}

impl FromStr for Condition {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(x) = s.strip_prefix("acc < ") {
            Ok(LessThan(x.parse().map_err(|_| "invalid operand")?))
        } else if let Some(x) = s.strip_prefix("acc > ") {
            Ok(GreaterThan(x.parse().map_err(|_| "invalid operand")?))
        } else {
            Err("invalid condition")
        }
    }
}

impl Condition {
    fn test(self, acc: i64) -> bool {
        match self {
            Always => true,
            LessThan(x) => acc < x,
            GreaterThan(x) => acc > x,
        }
    }

    fn partition(self, dist: Distribution) -> (Distribution, Distribution) {
        match self {
            Always => (dist, Distribution::default()),
            LessThan(x) => dist.split_at(x),
            GreaterThan(x) => {
                let (left, right) = dist.split_at(x + 1);
                (right, left)
            }
        }
    }
}

#[derive(Default)]
struct Distribution(BTreeMap<i64, isize>);

impl From<Range<i64>> for Distribution {
    fn from(val: Range<i64>) -> Self {
        assert_ne!(val.start, val.end);
        Self(BTreeMap::from([(val.start, 1), (val.end, -1)]))
    }
}

impl std::ops::Add for Distribution {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self {
        self.0.merge(rhs.0, |_, a, b| a.strict_add(b));
        self.0.retain(|_, delta| *delta != 0);
        self
    }
}

impl Distribution {
    fn count(&self, x: i64) -> usize {
        self.0
            .range(..=x)
            .map(|(_, delta)| delta)
            .sum::<isize>()
            .try_into()
            .unwrap()
    }

    fn split_at(mut self, at: i64) -> (Self, Self) {
        let mut right = self.0.split_off(&at);
        let count: isize = self.0.values().sum();

        if count != 0 {
            self.0.insert(at, -count);
            *right.entry(at).or_default() += count;
        }

        (self, Self(right))
    }

    fn transform(self, op: Operation) -> Self {
        Self(
            self.0
                .into_iter()
                .map(|delta| op.apply_delta(delta))
                .collect(),
        )
    }
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    const INPUT: &str = include_str!("../test_data/day_11.txt");

    #[test_case(EXAMPLE => 3545)]
    #[test_case(INPUT => 13651832)]
    fn part_1(input: &str) -> i64 {
        super::part_1(input)
    }

    #[test_case(EXAMPLE => 40)]
    #[test_case(INPUT => 142616960451768)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
