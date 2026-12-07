use std::{collections::hash_map::Entry, num::ParseIntError, str::FromStr};

use rustc_hash::{FxBuildHasher, FxHashMap};
use smallvec::SmallVec;
use thiserror::Error;

struct LocationGraph(FxHashMap<LocationId, Location>);

impl LocationGraph {
    fn try_solve_description(&self, description: &UnsolvedLocation) -> Option<Coordinate> {
        match description {
            UnsolvedLocation::RelativeTo { offset, base } => self
                .try_solve_location(base)
                .map(|start| start.shift(*offset)),
            UnsolvedLocation::HalfwayBetween { first, second } => {
                let first = self.try_solve_location(first)?;
                let second = self.try_solve_location(second)?;
                Some(first.midpoint(second))
            }
        }
    }

    fn try_solve_location(&self, location: &LocationId) -> Option<Coordinate> {
        match &self.0[location] {
            Location::Solved(solution) => Some(*solution),
            Location::Unsolved(descriptions) => descriptions
                .iter()
                .find_map(|description| self.try_solve_description(description)),
        }
    }

    fn solve_shovel(&self) -> Option<Coordinate> {
        self.try_solve_location(&LocationId::new("SHOVEL"))
    }
}

impl FromStr for LocationGraph {
    type Err = ParseGraphError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map: FxHashMap<LocationId, Location> =
            FxHashMap::with_capacity_and_hasher(801, FxBuildHasher);

        for (index, line) in s.lines().enumerate() {
            let LineInfo(id, description) = line.parse().map_err(|kind| ParseGraphError {
                line_number: index + 1,
                kind,
            })?;

            match description {
                LineInfoKind::Solved(coordinate) => {
                    map.insert(id, Location::Solved(coordinate));
                }
                LineInfoKind::Unsolved(unsolved) => match map.entry(id) {
                    Entry::Vacant(entry) => {
                        entry.insert(Location::Unsolved(vec![unsolved]));
                    }
                    Entry::Occupied(mut entry) => {
                        if let Location::Unsolved(ref mut vec) = *entry.get_mut() {
                            vec.push(unsolved);
                        }
                    }
                },
            }
        }

        Ok(LocationGraph(map))
    }
}

#[derive(Debug, Error)]
struct ParseGraphError {
    line_number: usize,
    kind: ParseGraphErrorKind,
}

impl std::fmt::Display for ParseGraphError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ParseGraphError { line_number, kind } = self;
        write!(f, "Could not parse on line {line_number}: {kind}")
    }
}

struct LineInfo(LocationId, LineInfoKind);

impl FromStr for LineInfo {
    type Err = ParseGraphErrorKind;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (id, rest) = s
            .split_once(' ')
            .ok_or(ParseGraphErrorKind::InvalidDescriptionOpener)?;

        let id: LocationId = id.parse().map_err(ParseGraphErrorKind::InvalidId)?;

        let rest: SmallVec<[&str; 4]> = rest
            .strip_prefix("is ")
            .ok_or(ParseGraphErrorKind::InvalidDescriptionOpener)?
            .split_ascii_whitespace()
            .collect();

        let description = match rest.as_slice() {
            ["at", coordinates] => LineInfoKind::Solved(
                coordinates
                    .parse()
                    .map_err(ParseGraphErrorKind::InvalidAbsoluteCoordinates)?,
            ),
            [coordinates, "from", id] => LineInfoKind::Unsolved(UnsolvedLocation::RelativeTo {
                offset: coordinates
                    .parse()
                    .map_err(ParseGraphErrorKind::InvalidRelativeCoordinateOffset)?,
                base: id
                    .parse()
                    .map_err(ParseGraphErrorKind::InvalidRelativeCoordinateStart)?,
            }),
            ["between", first, "and", second] => {
                LineInfoKind::Unsolved(UnsolvedLocation::HalfwayBetween {
                    first: first
                        .parse()
                        .map_err(ParseGraphErrorKind::InvalidHalfwayBetweenStart)?,
                    second: second
                        .parse()
                        .map_err(ParseGraphErrorKind::InvalidHalfwayBetweenEnd)?,
                })
            }
            _ => return Err(ParseGraphErrorKind::UnexpectedDescriptionContents),
        };

        Ok(LineInfo(id, description))
    }
}

#[derive(Debug)]
enum LineInfoKind {
    Solved(Coordinate),
    Unsolved(UnsolvedLocation),
}

#[derive(Debug, Error)]
enum ParseGraphErrorKind {
    #[error("Expected a description to be of the form '<LOCATION> is <following description>'")]
    InvalidDescriptionOpener,
    #[error("Invalid location id: {0}")]
    InvalidId(ParseLocationError),
    #[error("Invalid absolute coordinates: {0}")]
    InvalidAbsoluteCoordinates(ParseCoordinateError),
    #[error("Invalid relative coordinate offset: {0}")]
    InvalidRelativeCoordinateOffset(ParseCoordinateError),
    #[error("Invalid relative coordinate start: {0}")]
    InvalidRelativeCoordinateStart(ParseLocationError),
    #[error("Invalid halfway between start: {0}")]
    InvalidHalfwayBetweenStart(ParseLocationError),
    #[error("Invalid halfway between end: {0}")]
    InvalidHalfwayBetweenEnd(ParseLocationError),
    #[error("Description does not follow any of the expected formats")]
    UnexpectedDescriptionContents,
}

#[derive(Debug)]
enum Location {
    Solved(Coordinate),
    Unsolved(Vec<UnsolvedLocation>),
}

#[derive(Debug, Clone)]
enum UnsolvedLocation {
    RelativeTo {
        offset: Offset,
        base: LocationId,
    },
    HalfwayBetween {
        first: LocationId,
        second: LocationId,
    },
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct LocationId(Box<str>);

impl LocationId {
    fn new(s: &str) -> Self {
        Self(Box::from(s))
    }
}

impl FromStr for LocationId {
    type Err = ParseLocationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            Err(ParseLocationError::EmptyLocation)
        } else if s.chars().any(|c| !c.is_ascii_uppercase()) {
            Err(ParseLocationError::UnexpectedCharacters(Box::from(s)))
        } else {
            Ok(LocationId::new(s))
        }
    }
}

#[derive(Debug, Error)]
enum ParseLocationError {
    #[error("LocationId cannot be an empty string")]
    EmptyLocation,
    #[error("LocationId must be only uppercase alphabetic characters: got {0}")]
    UnexpectedCharacters(Box<str>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Coordinate {
    x: u32,
    y: u32,
}

impl Coordinate {
    fn shift(self, offset: Offset) -> Self {
        let Coordinate { x, y } = self;

        let Offset {
            x: offset_x,
            y: offset_y,
        } = offset;

        Coordinate {
            x: x.checked_add_signed(offset_x)
                .expect("Expected only positive coordinates"),
            y: y.checked_add_signed(offset_y)
                .expect("Expected only positive coordinates"),
        }
    }

    fn midpoint(self, other: Self) -> Self {
        Coordinate {
            x: self.x.midpoint(other.x),
            y: self.y.midpoint(other.y),
        }
    }
}

impl FromStr for Coordinate {
    type Err = ParseCoordinateError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s
            .split_once(',')
            .ok_or(ParseCoordinateError::MissingComma)?;
        let x = x.parse().map_err(ParseCoordinateError::InvalidX)?;
        let y = y.parse().map_err(ParseCoordinateError::InvalidY)?;
        Ok(Coordinate { x, y })
    }
}

impl std::fmt::Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Coordinate { x, y } = self;
        write!(f, "{x},{y}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Offset {
    x: i32,
    y: i32,
}

impl FromStr for Offset {
    type Err = ParseCoordinateError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s
            .split_once(',')
            .ok_or(ParseCoordinateError::MissingComma)?;
        let x = x.parse().map_err(ParseCoordinateError::InvalidX)?;
        let y = y.parse().map_err(ParseCoordinateError::InvalidY)?;
        Ok(Offset { x, y })
    }
}

#[derive(Debug, Error)]
enum ParseCoordinateError {
    #[error("invalid x coordinate: {0}")]
    InvalidX(ParseIntError),
    #[error("invalid y coordinate: {0}")]
    InvalidY(ParseIntError),
    #[error("Expected a comma delimiter between x and y coordinates")]
    MissingComma,
}

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-7.txt"
    ));

    let graph: LocationGraph = input.parse().unwrap();
    let answer = graph.solve_shovel().unwrap();
    println!("{answer}");
}
