use std::iter;

use itertools::iproduct;

pub fn part_1(input: &str) -> usize {
    parse_counts(input)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|&count| count < 4)
        .count()
}

pub fn part_2(input: &str) -> usize {
    let mut counts = parse_counts(input);
    let (n, m) = (counts.len(), counts[0].len());

    let mut stack: Vec<_> = counts
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, count)| count.is_some_and(|count| count < 4))
                .map(move |(j, _)| (i, j))
        })
        .collect();

    iter::from_fn(|| {
        let (i1, j1) = stack.pop()?;
        let is = i1.saturating_sub(1)..=(n - 1).min(i1 + 1);
        let js = j1.saturating_sub(1)..=(m - 1).min(j1 + 1);
        iproduct!(is, js)
            .filter(|&(i2, j2)| {
                (i1, j1) != (i2, j2)
                    && counts[i2][j2].as_mut().is_some_and(|count| {
                        *count -= 1;
                        *count == 3
                    })
            })
            .collect_into(&mut stack);
        Some(())
    })
    .count()
}

fn parse_counts(input: &str) -> Vec<Vec<Option<usize>>> {
    let grid: Vec<Vec<_>> = input
        .lines()
        .map(|line| line.bytes().map(|b| b == b'@').collect())
        .collect();
    let (n, m) = (grid.len(), grid[0].len());
    grid.iter()
        .enumerate()
        .map(|(i1, row)| {
            row.iter()
                .enumerate()
                .map(|(j1, &b)| {
                    b.then(|| {
                        let is = i1.saturating_sub(1)..=(n - 1).min(i1 + 1);
                        let js = j1.saturating_sub(1)..=(m - 1).min(j1 + 1);
                        iproduct!(is, js)
                            .filter(|&(i2, j2)| (i2, j2) != (i1, j1) && grid[i2][j2])
                            .count()
                    })
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const INPUT: &str = include_str!("../test_data/day_04.txt");

    const EXAMPLE: &str = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";

    #[test_case(EXAMPLE => 13)]
    #[test_case(INPUT => 1553)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    #[test_case(EXAMPLE => 43)]
    #[test_case(INPUT => 8442)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
