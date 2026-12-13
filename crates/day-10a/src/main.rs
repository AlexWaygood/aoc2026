use std::str::FromStr;

use rustc_hash::FxHashMap;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    fn shift(self, direction: Direction) -> Self {
        let Coordinate { x, y } = self;

        // Checking for underflow here is unnecessary,
        // as we know that all regions are surrounded by a ring of crystals.
        match direction {
            Direction::Up => Coordinate { x, y: y - 1 },
            Direction::Down => Coordinate { x, y: y + 1 },
            Direction::Left => Coordinate { x: x - 1, y },
            Direction::Right => Coordinate { x: x + 1, y },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const fn flip(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Shelter,
    Robot,
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Tile::Path),
            '#' => Ok(Tile::Crystal),
            'S' => Ok(Tile::Shelter),
            '@' => Ok(Tile::Robot),
            _ => Err(()),
        }
    }
}

struct Region {
    grid: FxHashMap<Coordinate, Tile>,
    robots: Vec<Coordinate>,
}

impl Region {
    fn shortest_route_from(&self, start: Coordinate, exclude: Option<Direction>) -> Option<u64> {
        [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ]
        .into_iter()
        .filter(|&direction| Some(direction) != exclude)
        .filter_map(|direction| {
            let new_coord = start.shift(direction);
            match &self.grid[&new_coord] {
                Tile::Shelter => Some(1),
                Tile::Path => {
                    Some(1 + self.shortest_route_from(new_coord, Some(direction.flip()))?)
                }
                Tile::Crystal | Tile::Robot => None,
            }
        })
        .min()
    }

    fn solve(&self) -> u64 {
        self.robots
            .iter()
            .map(|&robot| self.shortest_route_from(robot, None).unwrap())
            .sum()
    }
}

impl FromStr for Region {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut grid = FxHashMap::default();
        let mut robots = Vec::new();

        for (y, line) in s.lines().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                let coord = Coordinate { x, y };
                let tile = Tile::try_from(ch)?;
                grid.insert(coord, tile);
                if tile == Tile::Robot {
                    robots.push(coord);
                }
            }
        }

        Ok(Region { grid, robots })
    }
}

fn parse_input(input: &str) -> Vec<Region> {
    input.split("\n\n").map(|s| s.parse().unwrap()).collect()
}

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-10.txt"
    ));
    let regions = parse_input(input);
    let answer: u64 = regions.iter().map(Region::solve).product();
    println!("{answer}");
}
