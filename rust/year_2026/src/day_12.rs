use std::{
    array,
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
    num::NonZeroUsize as NZ,
};

const INF: usize = usize::MAX;
const EXPANSIONS: usize = 8;

const EAST: usize = 1;
const WEST: usize = 3;

type Costs = [[Option<NZ>; 4]; 4];
type CostTable = [Costs; 128];

pub fn part_1(input: &str) -> usize {
    let mut costs = [[[None; 4]; 4]; 128];

    let layouts: Vec<_> = input
        .split("\n\n\n")
        .map(|room| {
            let [name, recursive, mundane] = room.split("\n\n").next_chunk().unwrap();

            let &[name] = name.strip_circumfix("Room \"", "\":").unwrap().as_bytes() else {
                unreachable!()
            };
            let name = usize::from(name);

            costs[name] = mundane_costs(&flatten(mundane));

            (name, flatten(recursive))
        })
        .collect();

    costs = (0..EXPANSIONS).fold(costs, |costs, _| {
        let mut next = [[[None; 4]; 4]; 128];

        for (name, layout) in &layouts {
            next[*name] = recursive_costs(layout, &costs);
        }

        next
    });

    let (_, root) = layouts
        .iter()
        .find(|(name, _)| *name == usize::from(b'T'))
        .unwrap();

    recursive_costs(root, &costs)[WEST][EAST].unwrap().get()
}

fn mundane_costs(grid: &[u8]) -> Costs {
    let side = grid.len().isqrt();
    let doors = doors(side);

    let mut distances = vec![INF; grid.len()];
    let mut queue = VecDeque::new();

    door_costs(doors, |start| {
        distances.fill(INF);
        distances[start] = 0;
        queue.push_back(start);

        while let Some(p) = queue.pop_front() {
            let distance = distances[p] + 1;

            (0..4)
                .filter_map(|d| neighbor(p, side, d))
                .filter(|&q| {
                    let prev = &mut distances[q];

                    grid[q] != b'#' && *prev == INF && {
                        *prev = distance;
                        true
                    }
                })
                .collect_into(&mut queue);
        }

        doors.map(|p| distances[p])
    })
}

fn recursive_costs(layout: &[u8], costs: &CostTable) -> Costs {
    let side = layout.len().isqrt();
    let doors = doors(side);
    let doors = array::from_fn(|d| 4 * doors[d] + d);

    let mut distances = vec![INF; 4 * layout.len()];
    let mut heap = BinaryHeap::new();

    door_costs(doors, |start| {
        distances.fill(INF);
        distances[start] = 0;
        heap.push(Reverse((0, start)));

        while let Some(Reverse((distance, u))) = heap.pop() {
            if distance != distances[u] {
                continue;
            }

            let (p, d) = (u / 4, u % 4);

            let internal = costs[usize::from(layout[p])][d]
                .into_iter()
                .enumerate()
                .filter_map(|(e, cost)| Some((4 * p + e, cost?.get())));

            let external = neighbor(p, side, d).map(|q| (4 * q + (d ^ 2), 1));

            internal
                .chain(external)
                .filter_map(|(v, cost)| {
                    let next = distance.strict_add(cost);
                    let prev = &mut distances[v];

                    (next < *prev).then(|| {
                        *prev = next;
                        Reverse((next, v))
                    })
                })
                .collect_into(&mut heap);
        }

        doors.map(|p| distances[p])
    })
}

fn door_costs(doors: [usize; 4], mut search: impl FnMut(usize) -> [usize; 4]) -> Costs {
    let mut costs = [[None; 4]; 4];

    for a in 0..3 {
        let distances = search(doors[a]);

        for b in a + 1..4 {
            let cost = NZ::new(distances[b]).filter(|d| d.get() != INF);

            costs[a][b] = cost;
            costs[b][a] = cost;
        }
    }

    costs
}

fn doors(side: usize) -> [usize; 4] {
    let mid = side / 2;

    [
        mid,
        mid * side + side - 1,
        (side - 1) * side + mid,
        mid * side,
    ]
}

fn neighbor(p: usize, side: usize, d: usize) -> Option<usize> {
    match d {
        0 => p.checked_sub(side),
        1 => (p % side != side - 1).then_some(p + 1),
        2 => (p + side < side * side).then_some(p + side),
        3 => (!p.is_multiple_of(side)).then(|| p - 1),
        _ => unreachable!(),
    }
}

fn flatten(s: &str) -> Vec<u8> {
    s.lines().flat_map(str::bytes).collect()
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const EXAMPLE: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

    const INPUT: &str = include_str!("../test_data/day_12.txt");

    #[test_case(EXAMPLE => 19472200)]
    #[test_case(INPUT => 960306442706122)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }
}
