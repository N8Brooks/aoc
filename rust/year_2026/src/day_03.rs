use itertools::Itertools as _;

pub fn part_1(input: &str) -> usize {
    let grid: Vec<_> = input.lines().map(str::as_bytes).collect();

    grid.iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .positions(|&b| b == b'#')
                .array_combinations()
                .filter(|&[j1, j2]| {
                    grid.get(i + j2 - j1)
                        .is_some_and(|row| row[j1] == b'#' && row[j2] == b'#')
                })
                .count()
        })
        .sum()
}

pub fn part_2(input: &str) -> usize {
    let grid: Vec<_> = input.lines().map(str::as_bytes).collect();

    let trees: Vec<_> = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| row.iter().positions(|&b| b == b'#').map(move |j| [i, j]))
        .collect();

    trees
        .iter()
        .enumerate()
        .flat_map(|(k, &a)| {
            trees[k + 1..]
                .iter()
                .copied()
                .take_while(move |b| b[0] - a[0] <= a[1])
                .map(move |b| [a, b])
        })
        .filter_map(|[[i1, j1], [i2, j2]]| {
            let [di, dj] = [i2 - i1, j2.checked_sub(j1 + 1)? + 1];

            let [i3, j3] = [i1 + dj, j1 - di];
            let [i4, j4] = [i2 + dj, j2 - di];

            (grid.get(i4)?[j4] == b'#' && grid[i3][j3] == b'#').then_some(())
        })
        .count()
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const INPUT: &str = include_str!("../test_data/day_03.txt");

    const EXAMPLE_1_1: &str = "#...#
.....
.....
.....
#...#";

    const EXAMPLE_1_2: &str = ".#..#
.....
.....
.#..#
.....";

    const EXAMPLE_1_3: &str = ".....
.....
.##..
.##..
.....";

    const EXAMPLE_1_4: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE_1_5: &str = "#..#
.##.
.##.
#..#";

    const EXAMPLE_1_6: &str = "#...#
.....
..#.#
.....
#.#.#";

    const EXAMPLE_1_7: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const EXAMPLE_1_8: &str = ".##..
.##.#
.....
#.##.
..##.";

    const EXAMPLE_1_9: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const EXAMPLE_1_10: &str = "#####
#####
#####
#####
#####";

    #[test_case(EXAMPLE_1_1 => 1)]
    #[test_case(EXAMPLE_1_2 => 1)]
    #[test_case(EXAMPLE_1_3 => 1)]
    #[test_case(EXAMPLE_1_4 => 1)]
    #[test_case(EXAMPLE_1_5 => 2)]
    #[test_case(EXAMPLE_1_6 => 2)]
    #[test_case(EXAMPLE_1_7 => 2)]
    #[test_case(EXAMPLE_1_8 => 2)]
    #[test_case(EXAMPLE_1_9 => 5)]
    #[test_case(EXAMPLE_1_10 => 30)]
    #[test_case(INPUT => 306)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    const EXAMPLE_2_1: &str = "#...#
.....
.....
.....
#...#";

    const EXAMPLE_2_2: &str = ".#...
....#
.....
#....
...#.";

    const EXAMPLE_2_3: &str = "..#..
.....
#...#
.....
..#..";

    const EXAMPLE_2_4: &str = "....#..
.......
#......
.......
......#
.......
..#....";

    const EXAMPLE_2_5: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const EXAMPLE_2_6: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const EXAMPLE_2_7: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE_2_8: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test_case(EXAMPLE_2_1 => 1)]
    #[test_case(EXAMPLE_2_2 => 1)]
    #[test_case(EXAMPLE_2_3 => 1)]
    #[test_case(EXAMPLE_2_4 => 1)]
    #[test_case(EXAMPLE_2_5 => 6)]
    #[test_case(EXAMPLE_2_6 => 6)]
    #[test_case(EXAMPLE_2_7 => 5)]
    #[test_case(EXAMPLE_2_8 => 196)]
    #[test_case(INPUT => 1254)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
