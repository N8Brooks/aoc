use std::{
    iter::{once, repeat_n},
    num::NonZeroU8 as NZ,
    str::FromStr,
};

use itertools::chain;

type Cell = Option<NZ>;

const WALL: Cell = None;
const DAMAGED: Cell = NZ::new(0b111_111);

const SHAPES: &[u8; 6] = b"|-F7LJ";
const PRINT_TIMES: [usize; 6] = [2, 3, 5, 7, 11, 13];

const CONNECTS: [u8; 4] = [
    0b110_001, // North
    0b010_110, // East
    0b001_101, // South
    0b101_010, // West
];

pub fn part_1(input: &str) -> usize {
    solve::<false>(input)
}

pub fn part_2(input: &str) -> usize {
    solve::<true>(input)
}

fn solve<const SINGLE_LOOP: bool>(input: &str) -> usize {
    let mut grid: Grid = input.parse().unwrap();
    let mut stack = grid.traces.clone();

    if SINGLE_LOOP {
        grid.repair(&mut stack);
    } else {
        grid.propagate(&mut stack);
    }

    grid.print_time()
}

struct Grid {
    cells: Vec<Cell>,
    stride: usize,
    traces: Vec<usize>,
}

impl FromStr for Grid {
    type Err = &'static str;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let stride = input.lines().next().ok_or("empty input")?.len() + 2;

        let middle = input.lines().flat_map(|line| {
            let center = line.bytes().map(|b| {
                Ok(match b {
                    b'#' => WALL,
                    b'.' => DAMAGED,
                    b => NZ::new(1 << SHAPES.iter().position(|&c| c == b).ok_or("invalid shape")?),
                })
            });
            chain![once(Ok(WALL)), center, once(Ok(WALL))]
        });

        let cells: Vec<_> = chain![
            repeat_n(Ok(WALL), stride),
            middle,
            repeat_n(Ok(WALL), stride)
        ]
        .try_collect()?;

        let traces = cells
            .iter()
            .enumerate()
            .filter_map(|(p, cell)| cell.is_some().then_some(p))
            .collect();

        Ok(Grid {
            cells,
            stride,
            traces,
        })
    }
}

impl Grid {
    fn repair(&mut self, stack: &mut Vec<usize>) {
        let mut ids = vec![0; self.cells.len()];

        loop {
            self.propagate(stack);

            if self.components(&mut ids, stack) == 1 {
                assert!(
                    self.traces
                        .iter()
                        .all(|&p| { self.mask(p).is_power_of_two() })
                );
                return;
            }

            for i in 0..self.traces.len() {
                let p = self.traces[i];
                let current = self.mask(p);
                let mut candidates = current;

                for (mask, q) in CONNECTS.into_iter().zip(self.neighbors(p)) {
                    if ids[p] == ids[q] && current & !mask != 0 {
                        candidates &= !mask;
                    }
                }

                self.update(p, candidates, stack);
            }

            assert!(!stack.is_empty(), "deduction stalled");
        }
    }

    fn propagate(&mut self, stack: &mut Vec<usize>) {
        while let Some(p) = stack.pop() {
            let candidates = self.neighbors(p).into_iter().enumerate().fold(
                self.mask(p),
                |candidates, (d, q)| {
                    let mask = CONNECTS[d];
                    let opposite = CONNECTS[d ^ 2];
                    let neighbor = self.mask(q);

                    if neighbor & opposite == 0 {
                        candidates & !mask
                    } else if neighbor & !opposite == 0 {
                        candidates & mask
                    } else {
                        candidates
                    }
                },
            );

            self.update(p, candidates, stack);
        }
    }

    fn update(&mut self, p: usize, candidates: u8, stack: &mut Vec<usize>) {
        let next = Some(NZ::new(candidates).expect("contradiction"));

        if self.cells[p] != next {
            self.cells[p] = next;

            self.neighbors(p)
                .into_iter()
                .filter(|&q| self.cells[q].is_some())
                .collect_into(stack);
        }
    }

    fn components(&self, ids: &mut [usize], stack: &mut Vec<usize>) -> usize {
        debug_assert!(stack.is_empty());

        ids.fill(0);
        let mut count = 0;

        for &root in &self.traces {
            if ids[root] != 0 {
                continue;
            }

            count += 1;
            ids[root] = count;
            stack.push(root);

            while let Some(u) = stack.pop() {
                let candidates = self.mask(u);

                for (mask, v) in CONNECTS.into_iter().zip(self.neighbors(u)) {
                    if candidates & !mask == 0 && ids[v] == 0 {
                        ids[v] = count;
                        stack.push(v);
                    }
                }
            }
        }

        count
    }

    fn mask(&self, p: usize) -> u8 {
        self.cells[p].map_or(0, NZ::get)
    }

    fn neighbors(&self, p: usize) -> [usize; 4] {
        [p - self.stride, p + 1, p + self.stride, p - 1]
    }

    fn print_time(&self) -> usize {
        self.traces
            .iter()
            .map(|&p| (p, self.mask(p)))
            .filter(|&(_, mask)| mask.is_power_of_two())
            .map(|(p, mask)| {
                PRINT_TIMES[mask.trailing_zeros() as usize]
                    * (p / self.stride + 1000 * (p % self.stride - 1))
            })
            .sum()
    }
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const EXAMPLE_1: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const EXAMPLE_2: &str = "F-7
|#|
L-J";

    const EXAMPLE_3: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    const INPUT: &str = include_str!("../test_data/day_09.txt");

    #[test_case(EXAMPLE_1 => 290521)]
    #[test_case(EXAMPLE_2 => 50104)]
    #[test_case(EXAMPLE_3 => 1853455)]
    #[test_case(INPUT => 8117765593)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    #[test_case(EXAMPLE_1 => 662985)]
    #[test_case(EXAMPLE_3 => 2663193)]
    #[test_case(INPUT => 8827908951)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
