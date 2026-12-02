const ROYGBV: [u8; 6] = *b"oygbvr";

pub fn part_1(input: &str) -> usize {
    let (last, wraps) = input
        .bytes()
        .map(position)
        .fold((0, 0), |(prev, wraps), curr| {
            (curr, wraps + usize::from(curr <= prev))
        });

    ROYGBV.len() * wraps + last
}

pub fn part_2(input: &str) -> usize {
    input
        .bytes()
        .map(position)
        .min()
        .map_or(0, |min| ROYGBV.len() * (input.len() - 1) + min)
}

fn position(b: u8) -> usize {
    ROYGBV.iter().position(|&c| c == b).unwrap() + 1
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const INPUT: &str = include_str!("../test_data/day_02.txt");

    #[test_case("obbvb" => 16)]
    #[test_case("roygbv" => 11)]
    #[test_case("vbgyor" => 30)]
    #[test_case("vvvvvv" => 35)]
    #[test_case(INPUT => 3341)]
    fn part_1(input: &str) -> usize {
        super::part_1(input)
    }

    #[test_case("rybryb" => 32)]
    #[test_case("vrvbvg" => 33)]
    #[test_case("groovyyoyo" => 55)]
    #[test_case("roygbvroygbvroygbv" => 103)]
    #[test_case(INPUT => 5497)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
