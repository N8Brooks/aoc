use std::iter;

pub fn part_1(input: &str) -> u32 {
    let mut bin = input.chars().flat_map(|b| {
        let hex = b.to_digit(16).unwrap();
        (0..4).rev().map(move |i| (hex >> i) & 1)
    });

    iter::from_fn(|| {
        let version = (0..3).try_fold(0, |acc, _| bin.next().map(|b| (acc << 1) | b))?;
        let type_id = (0..3).try_fold(0, |acc, _| bin.next().map(|b| (acc << 1) | b))?;

        if type_id == 4 {
            bin.by_ref()
                .array_chunks::<5>()
                .find(|[b, ..]| *b == 0)
                .unwrap();
        } else {
            let length_type_id = bin.next()?;
            let n = if length_type_id == 0 { 15 } else { 11 };
            let _ = bin.advance_by(n);
        }

        Some(version)
    })
    .sum()
}

pub fn part_2(input: &str) -> usize {
    let bits = input.trim().chars().flat_map(|b| {
        let hex = b.to_digit(16).unwrap();
        (0..4).rev().map(move |i| (hex >> i) & 1)
    });

    BitReader { bits, pos: 0 }.evaluate()
}

struct BitReader<I> {
    bits: I,
    pos: usize,
}

impl<I: Iterator<Item = u32>> BitReader<I> {
    fn read(&mut self, n: usize) -> usize {
        self.pos += n;
        (0..n).fold(0, |acc, _| (acc << 1) | self.bits.next().unwrap() as usize)
    }

    fn evaluate(&mut self) -> usize {
        self.read(3); // Version
        let type_id = self.read(3);

        if type_id == 4 {
            return iter::successors(Some(self.read(5)), |&group| {
                (group & 16 != 0).then(|| self.read(5))
            })
            .fold(0, |acc, group| (acc << 4) | (group & 15));
        }

        let by_bits = self.read(1) == 0;
        let mut remaining = self.read(if by_bits { 15 } else { 11 });

        let mut operands = iter::from_fn(|| {
            if remaining == 0 {
                return None;
            }

            let start = self.pos;
            let value = self.evaluate();

            remaining -= if by_bits { self.pos - start } else { 1 };

            Some(value)
        });

        match type_id {
            0 => operands.sum(),
            1 => operands.product(),
            2 => operands.min().unwrap(),
            3 => operands.max().unwrap(),
            5..=7 => {
                let [a, b] = operands.next_chunk().unwrap();
                usize::from(match type_id {
                    5 => a > b,
                    6 => a < b,
                    7 => a == b,
                    _ => unreachable!(),
                })
            }
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use test_case::test_case;

    const INPUT: &str = include_str!("../test_data/day_16.txt");

    #[test_case("8A004A801A8002F478" => 16)]
    #[test_case("620080001611562C8802118E34" => 12)]
    #[test_case("C0015000016115A2E0802F182340" => 23)]
    #[test_case("A0016C880162017C3686B18A3D4780" => 31)]
    #[test_case(INPUT => 901)]
    fn part_1(input: &str) -> u32 {
        super::part_1(input)
    }

    #[test_case("C200B40A82" => 3)]
    #[test_case("04005AC33890" => 54)]
    #[test_case("880086C3E88112" => 7)]
    #[test_case("CE00C43D881120" => 9)]
    #[test_case("D8005AC2A8F0" => 1)]
    #[test_case("F600BC2D8F" => 0)]
    #[test_case("9C005AC2F8F0" => 0)]
    #[test_case("9C0141080250320F1802104A08" => 1)]
    #[test_case(INPUT => 110434737925)]
    fn part_2(input: &str) -> usize {
        super::part_2(input)
    }
}
