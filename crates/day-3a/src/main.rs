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
    fn increment_x(&self, by: usize) -> Self {
        Coordinate {
            x: self.x + by,
            y: self.y,
        }
    }

    fn increment_y(&self, by: usize) -> Self {
        Coordinate {
            x: self.x,
            y: self.y + by,
        }
    }
}

impl std::fmt::Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Coordinate { x, y } = self;
        write!(f, "({x}, {y})")
    }
}

struct Forest(FxHashMap<Coordinate, Position>);

impl Forest {
    fn count_squares_starting_at(&self, coord: Coordinate) -> usize {
        if self.0[&coord] == Position::Ground {
            return 0;
        }

        let mut count = 0;
        let mut size = 0;

        loop {
            size += 1;

            let top_right_vertex = coord.increment_x(size);
            let Some(position) = self.0.get(&top_right_vertex) else {
                break;
            };
            if position == &Position::Ground {
                continue;
            }
            let bottom_right_vertex = top_right_vertex.increment_y(size);
            let Some(position) = self.0.get(&bottom_right_vertex) else {
                break;
            };
            if position == &Position::Ground {
                continue;
            }
            let bottom_left_vertex = coord.increment_y(size);
            
            if self.0[&bottom_left_vertex] == Position::Tree {
                count += 1;
            }
        }

        count
    }

    fn count_all_squares(&self) -> usize {
        self.0
            .keys()
            .map(|coord| self.count_squares_starting_at(*coord))
            .sum()
    }
}

impl FromStr for Forest {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map = FxHashMap::default();
        for (y, line) in s.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                let pos = Position::try_from(c)?;
                map.insert(Coordinate { x, y }, pos);
            }
        }
        Ok(Forest(map))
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
.#..#
.....
.....
.#..#
.....",
        1
    )]
    #[test_case(
        "\
.....
.....
.##..
.##..
.....",
        1
    )]
    #[test_case(
        "\
#.###
.##.#
##.##
.#.#.
.##.#",
        1
    )]
    fn test_count_squares_in_forest(raw_forest: &str, expected_squares: usize) {
        assert_eq!(count_squares_in_forest(raw_forest), expected_squares);
    }
}
