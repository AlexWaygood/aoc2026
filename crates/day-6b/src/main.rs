use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::{SmallVec, smallvec};
use std::{num::ParseIntError, str::FromStr};
use thiserror::Error;

struct Graph(FxHashMap<LightId, Connections>);

impl Graph {
    fn find_2026_coordinate(&self) -> AbsoluteCoordinate {
        let Graph(map) = self;

        let mut vertices: SmallVec<[LightId; 4]> = smallvec![];
        let mut perimeter = FxHashSet::default();

        for (id, connections) in map {
            match connections.len() {
                2 => {
                    vertices.push(*id);
                    perimeter.insert(*id);
                }
                3 => {
                    perimeter.insert(*id);
                }
                4 => {}
                _ => unreachable!("All nodes should have 2, 3, or 4 connections"),
            }
        }

        let mut relative_coordinate_map = FxHashMap::default();

        let relative_northwest = vertices[0];
        relative_coordinate_map.insert(relative_northwest, RelativeCoordinate { x: 0, y: 0 });

        let mut current_node = relative_northwest;
        let mut previous_node = None;

        // Walk the perimeter in a fixed direction, until we can go no further in that direction.
        //
        // As we walk in that direction, `relative_coordinate_map` is populated with relative coordinates,
        // while `current` and `previous_map` track the current and previous nodes along the perimeter.
        // (As such, these two variables will reflect the last node along the walked edge after the
        // closure returns a value.)
        //
        // Returns a hashset of all nodes that appear along the walked edge.
        let mut walk_edge = |direction| {
            let mut edge = FxHashSet::from_iter([current_node]);
            loop {
                let next_node = map[&current_node]
                    .iter()
                    .copied()
                    .find(|id| Some(*id) != previous_node && perimeter.contains(id))
                    .unwrap();

                let next_coordinate = relative_coordinate_map[&current_node].shift(direction);
                relative_coordinate_map.insert(next_node, next_coordinate);
                edge.insert(next_node);
                previous_node = Some(current_node);
                current_node = next_node;

                if vertices.contains(&current_node) {
                    return edge;
                }
            }
        };

        // Start at the relative northwest corner. Walk south...
        let western_edge = walk_edge(Direction::South);
        // At the southwest corner, walk east...
        let southern_edge = walk_edge(Direction::East);
        // At the southeast corner, walk north...
        let eastern_edge = walk_edge(Direction::North);
        // And at the northwest corner, walk west...
        let northern_edge = walk_edge(Direction::West);

        // And that should have got us back to where we started, at the relative northwest corner.
        assert_eq!(relative_northwest, current_node);

        // The full perimeter establishes a ring of coordinates.
        let mut previous_ring = Ring {
            northern_edge,
            western_edge,
            southern_edge,
            eastern_edge,
        };

        // Iteratively work inwards, shrinking the ring each time,
        // until the map of relative coordinates is fully populated.
        while relative_coordinate_map.len() < map.len() {
            let mut next_ring = Ring::default();

            for (id, connections) in map {
                if relative_coordinate_map.contains_key(id) {
                    continue;
                }

                for connection in connections.iter() {
                    let (edge, inward) = if previous_ring.northern_edge.contains(connection) {
                        (&mut next_ring.northern_edge, Direction::South)
                    } else if previous_ring.western_edge.contains(connection) {
                        (&mut next_ring.western_edge, Direction::East)
                    } else if previous_ring.southern_edge.contains(connection) {
                        (&mut next_ring.southern_edge, Direction::North)
                    } else if previous_ring.eastern_edge.contains(connection) {
                        (&mut next_ring.eastern_edge, Direction::West)
                    } else {
                        continue;
                    };

                    edge.insert(*id);
                    let coordinate = relative_coordinate_map[connection];
                    relative_coordinate_map.insert(*id, coordinate.shift(inward));
                }
            }

            previous_ring = next_ring;
        }

        AbsoluteCoordinate::from(relative_coordinate_map[&LightId(2026)])
    }
}

impl FromStr for Graph {
    type Err = ParseGraphError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lights: FxHashMap<LightId, Connections> = FxHashMap::default();

        for (index, line) in s.lines().enumerate() {
            let light_info: LightInfo =
                line.parse()
                    .map_err(|err| ParseGraphError::ParseLineError {
                        line_number: index + 1,
                        err,
                    })?;

            lights
                .entry(light_info.id)
                .or_default()
                .extend_connections(&light_info.connections);

            for connection in &light_info.connections {
                lights
                    .entry(*connection)
                    .or_default()
                    .push_connection(light_info.id);
            }
        }

        for (id, connections) in &lights {
            let connection_count = connections.len();
            if !(2..=4).contains(&connection_count) {
                return Err(ParseGraphError::UnexpectedConnectionNumber {
                    id: *id,
                    received: connection_count,
                });
            }
        }

        Ok(Graph(lights))
    }
}

/// A "ring" of lights for which relative coordinates have been plotted.
///
/// We shrink this ring iteratively in `find_2026_coordinate()` until
/// all relative coordinates have been determined.
#[expect(clippy::struct_field_names)]
#[derive(Debug, Default)]
struct Ring {
    northern_edge: FxHashSet<LightId>,
    western_edge: FxHashSet<LightId>,
    southern_edge: FxHashSet<LightId>,
    eastern_edge: FxHashSet<LightId>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Direction {
    North,
    West,
    South,
    East,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct RelativeCoordinate {
    x: i16,
    y: i16,
}

impl RelativeCoordinate {
    const fn shift(self, direction: Direction) -> Self {
        let RelativeCoordinate { x, y } = self;

        match direction {
            Direction::North => RelativeCoordinate { x, y: y - 1 },
            Direction::West => RelativeCoordinate { x: x - 1, y },
            Direction::South => RelativeCoordinate { x, y: y + 1 },
            Direction::East => RelativeCoordinate { x: x + 1, y },
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct AbsoluteCoordinate {
    x: i16,
    y: i16,
}

impl From<RelativeCoordinate> for AbsoluteCoordinate {
    fn from(relative: RelativeCoordinate) -> Self {
        // The following obtained by plotting the whole map
        // and then printing out the relative and absolute coordinates
        // of the lights given in the puzzle.

        // Original relative coordinates -> absolute coordinates
        //
        // (36, 13) -> (47, 30)
        // (7,  31) -> (29, 59)
        // (31, 4)  -> (56, 35)

        // relative rotated 90 -> absolute coordinates
        //
        // (-13, 36) -> (47, 30)
        // (-31, 7) -> (29, 59)
        // (-4, 31)  -> (56, 35)

        // ergo absolute_x = -relative_y + 60.

        // relative rotated 270 -> absolute coordinates
        //
        // (13, -36) -> (47, 30)
        // (31, -7) -> (29, 59)
        // (4, -31)  -> (56, 35)

        // ergo absolute_y = -relative_x + 66.
        AbsoluteCoordinate {
            x: -relative.y + 60,
            y: -relative.x + 66,
        }
    }
}

#[derive(Debug, Error)]
enum ParseGraphError {
    #[error("Error parsing line {line_number}: {err}")]
    ParseLineError {
        line_number: usize,
        err: ParseLightError,
    },
    #[error(
        "Expected only 2, 3 or 4 connections for any light: received {received} for light {id}"
    )]
    UnexpectedConnectionNumber { id: LightId, received: usize },
}

#[derive(Debug, Default)]
struct Connections(FxHashSet<LightId>);

impl Connections {
    fn extend_connections(&mut self, connections: &[LightId]) {
        self.0.extend(connections);
    }

    fn push_connection(&mut self, connection: LightId) {
        self.0.insert(connection);
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    fn iter(&self) -> impl Iterator<Item = &LightId> {
        self.0.iter()
    }
}

#[derive(Debug)]
struct LightInfo {
    id: LightId,
    connections: SmallVec<[LightId; 4]>,
}

impl FromStr for LightInfo {
    type Err = ParseLightError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (id, raw_connections) = s.split_once('-').ok_or(ParseLightError::ExpectedAHyphen)?;

        let id = id.parse().map_err(ParseLightError::UnparsableId)?;

        let mut connections = smallvec![];

        for (index, connection) in raw_connections.split(',').enumerate() {
            let connection =
                connection
                    .parse()
                    .map_err(|err| ParseLightError::UnparseableConnection {
                        connection_index: index + 1,
                        err,
                    })?;
            connections.push(connection);
        }

        if connections.is_empty() {
            Err(ParseLightError::ExpectedConnections)
        } else {
            Ok(LightInfo { id, connections })
        }
    }
}

#[derive(Debug, Error)]
enum ParseLightError {
    #[error("Unparsable ID: {0}")]
    UnparsableId(ParseIdError),
    #[error("Connection {connection_index} was unparseable: {err}")]
    UnparseableConnection {
        connection_index: usize,
        err: ParseIdError,
    },
    #[error("Expected a hyphen separating the ID and connections")]
    ExpectedAHyphen,
    #[error("Expected at least one connection")]
    ExpectedConnections,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct LightId(u16);

impl FromStr for LightId {
    type Err = ParseIdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(LightId(s.parse()?))
    }
}

impl std::fmt::Display for LightId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Error)]
struct ParseIdError(#[from] ParseIntError);

impl std::fmt::Display for ParseIdError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ParseIdError(payload) = self;
        write!(f, "Could not parse ID: {payload}")
    }
}

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-6.txt"
    ));

    let graph: Graph = input.parse().unwrap();
    println!("{:?}", graph.find_2026_coordinate());
}
