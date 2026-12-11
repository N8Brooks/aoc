use std::{
    collections::VecDeque,
    iter::repeat,
    simd::{Simd, cmp::SimdOrd, num::SimdUint},
    str::FromStr,
};

use hashbrown::HashSet;

const MAX_ROBOTS: usize = 12;

type State = [u16; MAX_ROBOTS];
type Steps = [u16; 4];

pub fn part_1(input: &str) -> usize {
    solve(input, Region::total_distance)
}

pub fn part_2(input: &str) -> usize {
    solve(input, Region::shortest_sequence)
}

fn solve(input: &str, f: impl Fn(&Region) -> usize) -> usize {
    input
        .split("\n\n")
        .map(|s| f(&s.parse().unwrap()))
        .product()
}

struct Region {
    start: State,
    moves: Vec<[u16; 4]>,
    distances: Vec<Steps>,
}

impl FromStr for Region {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let stride = s.lines().next().ok_or("empty input")?.len();

        let grid: Vec<_> = s.lines().flat_map(|line| line.bytes()).collect();

        if grid.len() > 1 << 16 {
            return Err("grid too large");
        }

        let mut robots = grid
            .iter()
            .enumerate()
            .filter_map(|(p, &b)| (b == b'@').then_some(p as u16));

        let start = robots.by_ref().chain(repeat(0)).next_chunk().unwrap();

        if robots.next().is_some() {
            return Err("too many robots");
        }

        let moves: Vec<_> = grid
            .iter()
            .enumerate()
            .map(|(p, &b)| {
                if b == b'#' {
                    return [0; 4];
                }

                [p - stride, p + 1, p + stride, p - 1]
                    .map(|q| if grid[q] == b'#' { p as u16 } else { q as u16 })
            })
            .collect();

        let mut queue: VecDeque<_> = grid
            .iter()
            .enumerate()
            .filter_map(|(p, &b)| (b == b'S').then_some(p as u16))
            .collect();

        const UNVISITED: Steps = [u16::MAX; 4];

        let mut distances = vec![UNVISITED; grid.len()];
        distances[0] = [0; 4];

        for &p in &queue {
            distances[p as usize] = [0; 4];
        }

        while let Some(p) = queue.pop_front() {
            for (d, q) in moves[p as usize].into_iter().enumerate() {
                if distances[q as usize] == UNVISITED {
                    let mut distance = distances[p as usize];
                    distance[d ^ 2] += 1;

                    distances[q as usize] = distance;
                    queue.push_back(q);
                }
            }
        }

        Ok(Region {
            start,
            moves,
            distances,
        })
    }
}

impl Region {
    fn total_distance(&self) -> usize {
        self.start
            .into_iter()
            .flat_map(|p| self.distances[p as usize])
            .map(usize::from)
            .sum()
    }

    fn shortest_sequence(&self) -> usize {
        let mut seen = HashSet::new();
        let mut buckets: [Vec<(State, usize)>; 3] = Default::default();

        let h0 = self.heuristic(self.start);
        buckets[h0 % 3].push((self.start, h0));

        for f1 in h0.. {
            while let Some((state, h1)) = buckets[f1 % 3].pop() {
                if !seen.insert(state) {
                    continue;
                }

                if h1 == 0 {
                    return f1;
                }

                for next in self.successors(state) {
                    if seen.contains(&next) {
                        continue;
                    }

                    let h2 = self.heuristic(next);
                    let f2 = f1 + 1 + h2 - h1;
                    buckets[f2 % 3].push((next, h2));
                }
            }

            assert!(buckets.iter().any(|b| !b.is_empty()), "no solution");
        }

        unreachable!()
    }

    fn heuristic(&self, state: State) -> usize {
        state
            .into_iter()
            .map(|p| self.distances[p as usize])
            .map(Simd::from_array)
            .fold(Simd::<u16, 4>::splat(0), SimdOrd::simd_max)
            .cast::<usize>()
            .reduce_sum()
    }

    fn successors(&self, state: State) -> [State; 4] {
        let mut next = [[0; MAX_ROBOTS]; 4];

        for (i, p) in state.into_iter().enumerate() {
            for (state, q) in next.iter_mut().zip(self.moves[p as usize]) {
                state[i] = q;
            }
        }

        next
    }
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    const INPUT: &str = include_str!("../test_data/day_10.txt");

    #[test_case(EXAMPLE => 48384)]
    #[test_case(INPUT => 45408190464)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    #[test_case(EXAMPLE => 21 * 16 * 34)]
    #[test_case(INPUT => 1076446800)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
