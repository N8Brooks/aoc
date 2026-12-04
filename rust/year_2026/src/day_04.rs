use itertools::Itertools as _;

pub fn part_1(input: &str) -> usize {
    input.lines().map(shortest_period).sum()
}

pub fn part_2(input: &str) -> usize {
    let s = input.replace('\n', "");
    shortest_period(&s)
}

fn shortest_period(s: &str) -> usize {
    let bytes = s.as_bytes();
    let n = bytes.len();

    (1..bytes.len())
        .find(|&p| {
            (0..p.min(n - p)).all(|i| {
                bytes[i..]
                    .iter()
                    .step_by(p)
                    .filter(|&&b| b != b'?')
                    .all_equal()
            })
        })
        .unwrap_or(n)
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const INPUT: &str = include_str!("../test_data/day_04.txt");

    #[test_case("rgbrgbrgbr" => 3)]
    #[test_case("?rv" => 2)]
    #[test_case("o??v???y" => 5)]
    #[test_case("??bg?v??" => 4)]
    #[test_case("??b?????" => 1)]
    #[test_case("???" => 1)]
    #[test_case(INPUT => 7918)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    const EXAMPLE_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test_case(EXAMPLE_2 => 16)]
    #[test_case(INPUT => 1738)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
