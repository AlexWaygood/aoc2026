use rustc_hash::FxHashSet;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Colour {
    type Error = ();

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Colour::Red),
            'o' => Ok(Colour::Orange),
            'y' => Ok(Colour::Yellow),
            'g' => Ok(Colour::Green),
            'b' => Ok(Colour::Blue),
            'v' => Ok(Colour::Violet),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct BarCodeElement(Option<Colour>);

struct BarCode(Vec<BarCodeElement>);

impl BarCode {
    fn minimum_instructions_to_print(&self) -> usize {
        let length = self.0.len();

        (1..=length)
            .find(|chunk_size| {
                let segments: SegmentedBarCode = self.0.chunks(*chunk_size).collect();
                segments.constitutes_valid_instruction()
            })
            .expect("Every barcode should always be printable with at least one instruction count")
    }
}

impl FromStr for BarCode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut colours = Vec::with_capacity(s.len());
        for c in s.chars() {
            if let Ok(colour) = Colour::try_from(c) {
                colours.push(BarCodeElement(Some(colour)));
            } else if c == '?' {
                colours.push(BarCodeElement(None));
            } else {
                return Err(());
            }
        }
        Ok(BarCode(colours))
    }
}

struct SegmentedBarCode<'a>(Vec<&'a [BarCodeElement]>);

impl SegmentedBarCode<'_> {
    fn constitutes_valid_instruction(&self) -> bool {
        (0..self.0[0].len()).all(|index| {
            let colours_at_index: FxHashSet<Colour> = self
                .0
                .iter()
                .filter_map(|segment| segment.get(index)?.0)
                .collect();
            colours_at_index.len() <= 1
        })
    }
}

impl<'a> FromIterator<&'a [BarCodeElement]> for SegmentedBarCode<'a> {
    fn from_iter<I: IntoIterator<Item = &'a [BarCodeElement]>>(iter: I) -> Self {
        SegmentedBarCode(iter.into_iter().collect())
    }
}

fn solve(input: &str) -> usize {
    input
        .lines()
        .map(|line| {
            let barcode: BarCode = line.parse().unwrap();
            barcode.minimum_instructions_to_print()
        })
        .sum()
}

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-4.txt"
    ));
    println!("{}", solve(input));
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case("rgbrgbrgbr", 3)]
    #[test_case("?rv", 2)]
    #[test_case("o??v???y", 5)]
    #[test_case("??bg?v??", 4)]
    #[test_case("??b?????", 1)]
    #[test_case("???", 1)]
    fn test(input: &str, expected: usize) {
        assert_eq!(solve(input), expected);
    }
}
