use std::str::FromStr;

use rustc_hash::FxHashMap;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Position {
    Tree,
    Ground,
}

impl TryFrom<char> for Position {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Position::Tree),
            '.' => Ok(Position::Ground),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    fn increment(&self, by: Increment) -> Option<Self> {
        Some(Coordinate {
            x: self.x.checked_add_signed(by.x)?,
            y: self.y.checked_add_signed(by.y)?,
        })
    }
}

impl std::fmt::Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Coordinate { x, y } = self;
        write!(f, "({x}, {y})")
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
struct Increment {
    x: isize,
    y: isize,
}

impl std::fmt::Debug for Increment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Increment { x, y } = self;
        write!(f, "({x}, {y})")
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct SquareSpec {
    top_right: Increment,
    bottom_right: Increment,
    bottom_left: Increment,
}

fn possible_specs_with_size(size: usize) -> impl Iterator<Item = SquareSpec> {
    let size = isize::try_from(size).expect("Should always be able to fit `size` into an isize");
    (0..size).map(move |shift| SquareSpec {
        top_right: Increment {
            x: size - shift,
            y: shift,
        },
        bottom_right: Increment {
            x: size - (shift * 2),
            y: size,
        },
        bottom_left: Increment {
            x: -shift,
            y: size - shift,
        },
    })
}

struct Forest {
    map: FxHashMap<Coordinate, Position>,
    size: usize,
}

impl Forest {
    fn spec_is_valid_square(&self, top_left: Coordinate, spec: SquareSpec) -> bool {
        let SquareSpec {
            top_right,
            bottom_right,
            bottom_left,
        } = spec;

        [top_right, bottom_right, bottom_left]
            .iter()
            .all(|increment| {
                top_left
                    .increment(*increment)
                    .and_then(|coordinate| self.map.get(&coordinate))
                    .is_some_and(|position| position == &Position::Tree)
            })
    }

    fn count_squares_starting_at(&self, coord: Coordinate) -> usize {
        if self.map[&coord] == Position::Ground {
            return 0;
        }

        let mut count = 0;

        for size in 1..=self.size {
            for spec in possible_specs_with_size(size) {
                if self.spec_is_valid_square(coord, spec) {
                    count += 1;
                }
            }
        }

        count
    }

    fn count_all_squares(&self) -> usize {
        self.map
            .keys()
            .map(|coord| self.count_squares_starting_at(*coord))
            .sum()
    }
}

impl FromStr for Forest {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map = FxHashMap::default();
        let mut max_y = 0;
        for (y, line) in s.lines().enumerate() {
            max_y = y;
            for (x, c) in line.chars().enumerate() {
                let pos = Position::try_from(c)?;
                map.insert(Coordinate { x, y }, pos);
            }
        }
        Ok(Forest { map, size: max_y + 1 })
    }
}

fn count_squares_in_forest(raw_forest: &str) -> usize {
    let forest: Forest = raw_forest.parse().unwrap();
    forest.count_all_squares()
}

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-3.txt"
    ));
    let total_squares = count_squares_in_forest(input);
    println!("{total_squares}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case(
        "\
#...#
.....
.....
.....
#...#",
        1
    )]
    #[test_case(
        "\
.#...
....#
.....
#....
...#.",
        1
    )]
    #[test_case(
            "\
..#..
.....
#...#
.....
..#..",
        1
    )]
    #[test_case(
        "\
....#..
.......
#......
.......
......#
.......
..#....",
        1
    )]
    fn test_count_squares_in_forest(raw_forest: &str, expected_squares: usize) {
        assert_eq!(count_squares_in_forest(raw_forest), expected_squares);
    }
}
