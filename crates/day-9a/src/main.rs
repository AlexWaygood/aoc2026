use std::{cell::Cell, fmt::Write, str::FromStr};

use rustc_hash::FxHashMap;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    fn shift(self, direction: TraceDirection) -> Option<Self> {
        let Coordinate { x, y } = self;

        match direction {
            TraceDirection::Up => y.checked_sub(1).map(|y| Coordinate { x, y }),
            TraceDirection::Down => Some(Coordinate { x, y: y + 1 }),
            TraceDirection::Left => x.checked_sub(1).map(|x| Coordinate { x, y }),
            TraceDirection::Right => Some(Coordinate { x: x + 1, y }),
        }
    }

    const fn position_factor(self) -> usize {
        1 + self.x * 1_000 + self.y
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TraceDirection {
    Up,
    Down,
    Left,
    Right,
}

impl TraceDirection {
    const fn flip(self) -> Self {
        match self {
            TraceDirection::Up => TraceDirection::Down,
            TraceDirection::Down => TraceDirection::Up,
            TraceDirection::Left => TraceDirection::Right,
            TraceDirection::Right => TraceDirection::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    DamagedTrace,
    UndamagedTrace(UndamagedTraceTile),
    Obstruction,
}

impl Tile {
    const fn is_damaged(self) -> bool {
        matches!(self, Self::DamagedTrace)
    }

    const fn base_microseconds(self) -> usize {
        match self {
            Self::DamagedTrace | Self::Obstruction => 0,
            Self::UndamagedTrace(UndamagedTraceTile::Verticle) => 2,
            Self::UndamagedTrace(UndamagedTraceTile::Horizontal) => 3,
            Self::UndamagedTrace(UndamagedTraceTile::DownRight) => 5,
            Self::UndamagedTrace(UndamagedTraceTile::DownLeft) => 7,
            Self::UndamagedTrace(UndamagedTraceTile::UpRight) => 11,
            Self::UndamagedTrace(UndamagedTraceTile::UpLeft) => 13,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '|' => Ok(Self::UndamagedTrace(UndamagedTraceTile::Verticle)),
            '-' => Ok(Self::UndamagedTrace(UndamagedTraceTile::Horizontal)),
            'F' => Ok(Self::UndamagedTrace(UndamagedTraceTile::DownRight)),
            '7' => Ok(Self::UndamagedTrace(UndamagedTraceTile::DownLeft)),
            'L' => Ok(Self::UndamagedTrace(UndamagedTraceTile::UpRight)),
            'J' => Ok(Self::UndamagedTrace(UndamagedTraceTile::UpLeft)),
            '.' => Ok(Self::DamagedTrace),
            '#' => Ok(Self::Obstruction),
            _ => Err(()),
        }
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(match self {
            Tile::DamagedTrace => '.',
            Tile::UndamagedTrace(UndamagedTraceTile::Verticle) => '|',
            Tile::UndamagedTrace(UndamagedTraceTile::Horizontal) => '-',
            Tile::UndamagedTrace(UndamagedTraceTile::DownRight) => 'F',
            Tile::UndamagedTrace(UndamagedTraceTile::DownLeft) => '7',
            Tile::UndamagedTrace(UndamagedTraceTile::UpRight) => 'L',
            Tile::UndamagedTrace(UndamagedTraceTile::UpLeft) => 'J',
            Tile::Obstruction => '#',
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum UndamagedTraceTile {
    Verticle,   // |
    Horizontal, // -
    DownRight,  // F
    DownLeft,   // 7
    UpRight,    // L
    UpLeft,     // J
}

impl UndamagedTraceTile {
    const fn trace(self) -> [TraceDirection; 2] {
        match self {
            UndamagedTraceTile::Verticle => [TraceDirection::Up, TraceDirection::Down],
            UndamagedTraceTile::Horizontal => [TraceDirection::Left, TraceDirection::Right],
            UndamagedTraceTile::DownRight => [TraceDirection::Down, TraceDirection::Right],
            UndamagedTraceTile::DownLeft => [TraceDirection::Down, TraceDirection::Left],
            UndamagedTraceTile::UpRight => [TraceDirection::Up, TraceDirection::Right],
            UndamagedTraceTile::UpLeft => [TraceDirection::Up, TraceDirection::Left],
        }
    }
}

const fn microseconds(coordinate: Coordinate, tile: Tile) -> usize {
    coordinate.position_factor() * tile.base_microseconds()
}

struct MainFrame(FxHashMap<Coordinate, Cell<Tile>>);

impl MainFrame {
    fn total_microseconds(&self) -> usize {
        self.0.iter().map(|(k, v)| microseconds(*k, v.get())).sum()
    }

    fn can_connect_to(&self, coordinate: Coordinate, direction: TraceDirection) -> Option<bool> {
        let Some(neighbour) = coordinate
            .shift(direction)
            .and_then(|coordinate| self.0.get(&coordinate))
        else {
            return Some(false);
        };
        match neighbour.get() {
            Tile::Obstruction => Some(false),
            Tile::DamagedTrace => None,
            Tile::UndamagedTrace(tile) => Some(tile.trace().contains(&direction.flip())),
        }
    }

    fn neighbour_information(&self, coordinate: Coordinate) -> NeighbourInformation {
        NeighbourInformation {
            up: self.can_connect_to(coordinate, TraceDirection::Up),
            down: self.can_connect_to(coordinate, TraceDirection::Down),
            left: self.can_connect_to(coordinate, TraceDirection::Left),
            right: self.can_connect_to(coordinate, TraceDirection::Right),
        }
    }

    fn fill_in_gaps(&self) -> bool {
        let mut changed = false;
        for (coordinate, trace) in &self.0 {
            if trace.get().is_damaged()
                && let Some(new) = self.neighbour_information(*coordinate).solved_tile()
            {
                changed = true;
                trace.set(Tile::UndamagedTrace(new));
            }
        }
        changed
    }

    fn solve(&self) {
        while self.fill_in_gaps() {
            continue;
        }
    }
}

impl FromStr for MainFrame {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map = FxHashMap::default();

        for (y, line) in s.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                map.insert(Coordinate { x, y }, Cell::new(Tile::try_from(c)?));
            }
        }
        Ok(MainFrame(map))
    }
}

impl std::fmt::Display for MainFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut x = 0;
        let mut y = 0;

        loop {
            let coord = Coordinate { x, y };
            let Some(tile) = self.0.get(&coord) else {
                if x == 0 {
                    break;
                }
                x = 0;
                y += 1;
                continue;
            };
            if x == 0 && y != 0 {
                f.write_char('\n')?;
            }
            tile.get().fmt(f)?;
            x += 1;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NeighbourInformation {
    up: Option<bool>,
    down: Option<bool>,
    left: Option<bool>,
    right: Option<bool>,
}

impl NeighbourInformation {
    const fn solved_tile(self) -> Option<UndamagedTraceTile> {
        match self {
            NeighbourInformation {
                up: Some(true),
                down: Some(true),
                ..
            }
            | NeighbourInformation {
                left: Some(false),
                right: Some(false),
                ..
            } => Some(UndamagedTraceTile::Verticle),

            NeighbourInformation {
                left: Some(true),
                right: Some(true),
                ..
            }
            | NeighbourInformation {
                up: Some(false),
                down: Some(false),
                ..
            } => Some(UndamagedTraceTile::Horizontal),

            NeighbourInformation {
                up: Some(true),
                left: Some(true),
                ..
            }
            | NeighbourInformation {
                down: Some(false),
                right: Some(false),
                ..
            } => Some(UndamagedTraceTile::UpLeft),

            NeighbourInformation {
                up: Some(true),
                right: Some(true),
                ..
            }
            | NeighbourInformation {
                down: Some(false),
                left: Some(false),
                ..
            } => Some(UndamagedTraceTile::UpRight),

            NeighbourInformation {
                down: Some(true),
                left: Some(true),
                ..
            }
            | NeighbourInformation {
                up: Some(false),
                right: Some(false),
                ..
            } => Some(UndamagedTraceTile::DownLeft),

            NeighbourInformation {
                down: Some(true),
                right: Some(true),
                ..
            }
            | NeighbourInformation {
                up: Some(false),
                left: Some(false),
                ..
            } => Some(UndamagedTraceTile::DownRight),

            _ => None,
        }
    }
}

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-9.txt"
    ));
    let main_frame: MainFrame = input.parse().unwrap();
    main_frame.solve();
    println!("{}", main_frame.total_microseconds());
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    #[test_case(
        "\
...#..
......
F...F.
L..7..
......
...#..",
        "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ",
        290_521
    )]
    #[test_case(
        "\
F-7
|#|
L-J",
        "\
F-7
|#|
L-J",
        50104
    )]
    #[test_case(
        "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J",
        1_853_455
    )]
    fn test_solve_input(input: &str, solved: &str, microseconds: usize) {
        let main_frame: MainFrame = input.parse().unwrap();
        assert_eq!(main_frame.to_string(), input);
        main_frame.solve();
        assert_eq!(main_frame.to_string(), solved);
        assert_eq!(main_frame.total_microseconds(), microseconds);
    }

    #[test_case(Coordinate { x: 0, y: 0 }, UndamagedTraceTile::DownRight, 5)]
    #[test_case(Coordinate { x: 2, y: 25 }, UndamagedTraceTile::UpLeft, 26338)]
    fn test_microseconds(coordinate: Coordinate, tile: UndamagedTraceTile, expected: usize) {
        assert_eq!(
            microseconds(coordinate, Tile::UndamagedTrace(tile)),
            expected
        );
    }
}
