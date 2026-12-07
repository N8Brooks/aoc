use std::mem;

use arrayvec::ArrayVec;

pub fn part_1(input: &str) -> usize {
    let graph = parse_graph(input);
    let vertices: Vec<_> = (0..graph.len()).filter(|&u| !graph[u].is_empty()).collect();

    let n = vertices.len();
    let mut unseen = vec![true; graph.len()];
    let mut queue = Vec::with_capacity(n);
    let mut best = usize::MAX;

    vertices
        .into_iter()
        .min_by_key(|&u| {
            unseen.fill(true);
            unseen[u] = false;

            queue.clear();
            queue.push(u);

            let mut start = 0;
            let mut sum = 0;

            while queue.len() < n {
                sum += n - queue.len();

                if sum >= best {
                    return best;
                }

                let end = queue.len();

                for k in mem::replace(&mut start, end)..end {
                    let u = queue[k];
                    graph[u]
                        .iter()
                        .copied()
                        .filter(|&v| mem::take(&mut unseen[v]))
                        .collect_into(&mut queue);
                }
            }

            best = sum;
            sum
        })
        .unwrap()
}

pub fn part_2(input: &str, locations: [[u8; 2]; 3], target: usize) -> String {
    let graph = parse_graph(input);

    let mut placed = vec![None; graph.len()];
    let mut open = [true; 1 << 16];

    for (u, loc) in (1..).zip(locations) {
        placed[u] = Some(loc);
        open[index(loc)] = false;
    }

    place(&mut placed, &mut open, &graph);

    let [i, j] = placed[target].unwrap();
    format!("{i},{j}")
}

type Point = [u8; 2];

fn place(placed: &mut [Option<Point>], open: &mut [bool; 1 << 16], graph: &[ArrayVec<usize, 4>]) {
    let mut stack = Vec::with_capacity(graph.len());

    while let Some((u, candidates)) = next_vertex(placed, open, graph) {
        stack.push((u, candidates));

        while let Some((u, candidates)) = stack.last_mut() {
            // Undo previous placement.
            if let Some(loc) = placed[*u].take() {
                open[index(loc)] = true;
            }

            // Try next candidate.
            if let Some(loc) = candidates.pop() {
                placed[*u] = Some(loc);
                open[index(loc)] = false;
                break;
            }

            // Exhausted candidates; backtrack.
            stack.pop();
        }
    }
}

fn next_vertex(
    placed: &[Option<Point>],
    open: &[bool; 1 << 16],
    graph: &[ArrayVec<usize, 4>],
) -> Option<(usize, ArrayVec<Point, 4>)> {
    let choices = graph
        .iter()
        .enumerate()
        .filter(|&(u, _)| placed[u].is_none())
        .filter_map(|(u, vs)| {
            let mut anchors = vs.iter().filter_map(|&v| placed[v]);
            let [i, j] = anchors.next()?;

            let candidates: ArrayVec<_, _> = [[i + 1, j], [i - 1, j], [i, j + 1], [i, j - 1]]
                .into_iter()
                .filter(|&loc @ [i1, j1]| {
                    open[index(loc)]
                        && anchors.clone().all(|[i2, j2]| {
                            matches!((i1.abs_diff(i2), j1.abs_diff(j2)), (0, 1) | (1, 0))
                        })
                })
                .collect();

            Some((u, candidates))
        });
    // .min_by_key(|(_, candidates)| candidates.len())

    let mut best = None::<(usize, ArrayVec<Point, 4>)>;

    for next in choices {
        if next.1.len() <= 1 {
            return Some(next);
        }

        if best.as_ref().is_none_or(|(_, cs)| next.1.len() < cs.len()) {
            best = Some(next);
        }
    }

    best
}

fn parse_graph(input: &str) -> Vec<ArrayVec<usize, 4>> {
    input
        .lines()
        .flat_map(|line| {
            let (u, vs) = line.split_once('-').unwrap();
            let u: usize = u.parse().unwrap();
            let vs = vs.split(',').map(|v| v.parse().unwrap());
            vs.flat_map(move |v| [[u, v], [v, u]])
        })
        .fold(Vec::new(), |mut graph, [u, v]| {
            graph.resize_with(graph.len().max(u.max(v) + 1), ArrayVec::new);
            graph[u].push(v);
            graph
        })
}

fn index(point: Point) -> usize {
    u16::from_be_bytes(point) as usize
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const INPUT: &str = include_str!("../test_data/day_06.txt");

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test_case(EXAMPLE => 6)]
    #[test_case(INPUT => 1487)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    #[test_case(EXAMPLE, [[11, 20], [10, 22], [12, 20]], 7 => "12,22")]
    #[test_case(INPUT, [[47, 30], [29, 59], [56, 35]], 2026 => "42,55")]
    fn part_2(input: &str, locations: [[u8; 2]; 3], target: usize) -> String {
        super::part_2(input, locations, target)
    }
}
