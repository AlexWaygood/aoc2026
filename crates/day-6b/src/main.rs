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

        let mut next_node = *map[&relative_northwest].iter().next().unwrap();
        let mut next_coordinate = RelativeCoordinate { x: 0, y: 1 };
        relative_coordinate_map.insert(next_node, next_coordinate);

        let mut northwest_southwest_edge: FxHashSet<LightId> =
            FxHashSet::from_iter([relative_northwest, next_node]);

        loop {
            next_node = *map[&next_node]
                .iter()
                .find(|c| !northwest_southwest_edge.contains(*c) && perimeter.contains(c))
                .unwrap();
            next_coordinate = RelativeCoordinate {
                x: next_coordinate.x,
                y: next_coordinate.y + 1,
            };
            northwest_southwest_edge.insert(next_node);
            relative_coordinate_map.insert(next_node, next_coordinate);
            if vertices.contains(&next_node) {
                break;
            }
        }

        let relative_southwest = next_node;
        next_node = *map[&relative_southwest]
            .iter()
            .find(|c| !northwest_southwest_edge.contains(*c))
            .unwrap();

        let mut southwest_southeast_edge: FxHashSet<LightId> =
            FxHashSet::from_iter([relative_southwest, next_node]);

        next_coordinate = RelativeCoordinate {
            x: next_coordinate.x + 1,
            y: next_coordinate.y,
        };
        relative_coordinate_map.insert(next_node, next_coordinate);

        loop {
            next_node = *map[&next_node]
                .iter()
                .find(|c| !southwest_southeast_edge.contains(*c) && perimeter.contains(c))
                .unwrap();
            next_coordinate = RelativeCoordinate {
                x: next_coordinate.x + 1,
                y: next_coordinate.y,
            };
            southwest_southeast_edge.insert(next_node);
            relative_coordinate_map.insert(next_node, next_coordinate);
            if vertices.contains(&next_node) {
                break;
            }
        }

        let relative_southeast = next_node;
        next_node = *map[&relative_southeast]
            .iter()
            .find(|c| !southwest_southeast_edge.contains(*c))
            .unwrap();

        let mut southeast_northeast_edge: FxHashSet<LightId> =
            FxHashSet::from_iter([relative_southeast, next_node]);

        next_coordinate = RelativeCoordinate {
            x: next_coordinate.x,
            y: next_coordinate.y - 1,
        };
        relative_coordinate_map.insert(next_node, next_coordinate);

        loop {
            next_node = *map[&next_node]
                .iter()
                .find(|c| !southeast_northeast_edge.contains(*c) && perimeter.contains(c))
                .unwrap();
            next_coordinate = RelativeCoordinate {
                x: next_coordinate.x,
                y: next_coordinate.y - 1,
            };
            southeast_northeast_edge.insert(next_node);
            relative_coordinate_map.insert(next_node, next_coordinate);
            if vertices.contains(&next_node) {
                break;
            }
        }

        let relative_northeast = next_node;
        next_node = *map[&relative_northeast]
            .iter()
            .find(|c| !southeast_northeast_edge.contains(*c))
            .unwrap();

        let mut northeast_northwest_edge: FxHashSet<LightId> =
            FxHashSet::from_iter([relative_northeast, next_node]);

        next_coordinate = RelativeCoordinate {
            x: next_coordinate.x - 1,
            y: next_coordinate.y,
        };
        relative_coordinate_map.insert(next_node, next_coordinate);

        loop {
            next_node = *map[&next_node]
                .iter()
                .find(|c| !northeast_northwest_edge.contains(*c) && perimeter.contains(c))
                .unwrap();
            next_coordinate = RelativeCoordinate {
                x: next_coordinate.x - 1,
                y: next_coordinate.y,
            };
            northeast_northwest_edge.insert(next_node);
            relative_coordinate_map.insert(next_node, next_coordinate);
            if vertices.contains(&next_node) {
                break;
            }
        }

        assert_eq!(relative_northwest, next_node);

        let mut previous_northwest_southwest = northwest_southwest_edge;
        let mut previous_northeast_northwest = northeast_northwest_edge;
        let mut previous_southwest_southeast = southwest_southeast_edge;
        let mut previous_southeast_northeast = southeast_northeast_edge;

        while relative_coordinate_map.len() < map.len() {
            let mut next_northwest_southwest = FxHashSet::default();
            let mut next_northeast_northwest = FxHashSet::default();
            let mut next_southwest_southeast = FxHashSet::default();
            let mut next_southeast_northeast = FxHashSet::default();

            for (id, connections) in map {
                if relative_coordinate_map.contains_key(id) {
                    continue;
                }
                for connection in connections.iter() {
                    if previous_northeast_northwest.contains(connection) {
                        next_northeast_northwest.insert(*id);
                        let coordinate = relative_coordinate_map[connection];
                        relative_coordinate_map.insert(
                            *id,
                            RelativeCoordinate {
                                x: coordinate.x,
                                y: coordinate.y + 1,
                            },
                        );
                    } else if previous_northwest_southwest.contains(connection) {
                        next_northwest_southwest.insert(*id);
                        let coordinate = relative_coordinate_map[connection];
                        relative_coordinate_map.insert(
                            *id,
                            RelativeCoordinate {
                                x: coordinate.x + 1,
                                y: coordinate.y,
                            },
                        );
                    } else if previous_southwest_southeast.contains(connection) {
                        next_southwest_southeast.insert(*id);
                        let coordinate = relative_coordinate_map[connection];
                        relative_coordinate_map.insert(
                            *id,
                            RelativeCoordinate {
                                x: coordinate.x,
                                y: coordinate.y - 1,
                            },
                        );
                    } else if previous_southeast_northeast.contains(connection) {
                        next_southeast_northeast.insert(*id);
                        let coordinate = relative_coordinate_map[connection];
                        relative_coordinate_map.insert(
                            *id,
                            RelativeCoordinate {
                                x: coordinate.x - 1,
                                y: coordinate.y,
                            },
                        );
                    }
                }
            }

            previous_northeast_northwest = next_northeast_northwest;
            previous_northwest_southwest = next_northwest_southwest;
            previous_southwest_southeast = next_southwest_southeast;
            previous_southeast_northeast = next_southeast_northeast;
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

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct RelativeCoordinate {
    x: i16,
    y: i16,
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
