use std::{iter::repeat_with, ops::RangeInclusive};

use itertools::iproduct;

pub fn part_1(input: &str) -> usize {
    let (_, ys) = parse_input(input).unwrap();
    let y = ys.start().unsigned_abs();
    y * (y - 1) / 2
}

pub fn part_2(input: &str) -> usize {
    let (xs, ys) = parse_input(input).unwrap();

    let dx_lb = (8 * xs.start()).isqrt().div_ceil(2);

    iproduct!(dx_lb..=*xs.end(), *ys.start()..-ys.start())
        .filter(|&(mut dx, mut dy)| {
            let (mut x, mut y) = (0, 0);
            repeat_with(|| {
                x += dx;
                y += dy;
                dx = dx.saturating_sub(1);
                dy -= 1;
                (x, y)
            })
            .take_while(|(x, y)| x <= xs.end() && y >= ys.start())
            .any(|(x, y)| xs.contains(&x) && ys.contains(&y))
        })
        .count()
}

fn parse_input(
    input: &str,
) -> Result<(RangeInclusive<usize>, RangeInclusive<isize>), &'static str> {
    let (xs, ys) = input
        .strip_prefix("target area: x=")
        .ok_or("invalid prefix")?
        .split_once(", y=")
        .ok_or("invalid separator")?;

    Ok((parse_range(xs)?, parse_range(ys)?))
}

fn parse_range<T: std::str::FromStr>(input: &str) -> Result<RangeInclusive<T>, &'static str> {
    let (start, end) = input.split_once("..").ok_or("missing ..")?;
    Ok(start.parse().map_err(|_| "invalid start")?..=end.parse().map_err(|_| "invalid end")?)
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const INPUT: &str = include_str!("../test_data/day_17.txt");

    #[test_case("target area: x=20..30, y=-10..-5" => 45)]
    #[test_case(INPUT => 19503)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    #[test_case("target area: x=20..30, y=-10..-5" => 112)]
    #[test_case(INPUT => 5200)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
