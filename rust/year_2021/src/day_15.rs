use std::{iter, num::NonZeroUsize};

pub fn part_1(input: &str) -> usize {
    let map: Vec<_> = input.lines().map(str::as_bytes).collect();
    let risk = |i: usize, j: usize| NonZeroUsize::new(usize::from(map[i][j] - b'0')).unwrap();
    shortest_path(risk, (map.len(), map[0].len()))
}

pub fn part_2(input: &str) -> usize {
    let map: Vec<_> = input.lines().map(str::as_bytes).collect();
    let (n, m) = (map.len(), map[0].len());
    let risk = |i: usize, j: usize| {
        let b = map[i % n][j % m];
        NonZeroUsize::new((usize::from(b - b'1') + i / n + j / m) % 9 + 1).unwrap()
    };
    shortest_path(risk, (n * 5, m * 5))
}

fn shortest_path(risk: impl Fn(usize, usize) -> NonZeroUsize, (n, m): (usize, usize)) -> usize {
    const B: usize = 16;

    let stride = m + 2;
    let start = stride + 1;
    let end = n * stride + m;

    let mut map = vec![None; (n + 2) * stride];
    for (i, row) in map.chunks_exact_mut(stride).skip(1).take(n).enumerate() {
        for (j, cell) in row[1..=m].iter_mut().enumerate() {
            *cell = Some(risk(i, j));
        }
    }

    map[start] = None;

    let mut buckets: [Vec<usize>; B] = [const { Vec::new() }; B];
    buckets[0].push(start);

    let mut cost = 0;

    iter::from_fn(|| {
        let (g, pos) = (cost..cost + 10).find_map(|g| buckets[g % B].pop().map(|pos| (g, pos)))?;

        cost = g;

        [pos + 1, pos + stride, pos - 1, pos - stride]
            .into_iter()
            .filter_map(|pos| map[pos].take().map(|risk| (pos, risk)))
            .for_each(|(pos, risk)| buckets[(cost + risk.get()) % B].push(pos));

        Some((pos, cost))
    })
    .find(|&(pos, _)| pos == end)
    .map(|(_, cost)| cost)
    .unwrap()
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const INPUT: &str = include_str!("../test_data/day_15.txt");

    const EXAMPLE: &str = "1163751742
1381373672
2136511328
3694931569
7463417111
1319128137
1359912421
3125421639
1293138521
2311944581";

    #[test_case(EXAMPLE => 40)]
    #[test_case(INPUT => 527)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    #[test_case(EXAMPLE => 315)]
    #[test_case(INPUT => 2887)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
