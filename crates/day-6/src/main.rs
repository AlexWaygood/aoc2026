use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::{SmallVec, smallvec};
use std::{num::ParseIntError, str::FromStr};
use thiserror::Error;

struct Graph(FxHashMap<LightId, Connections>);

impl Graph {
    fn find_centre(&self) -> LightId {
        let Graph(map) = self;

        let mut ruled_out = FxHashSet::default();
        let mut next_ring = FxHashSet::default();

        for (id, connections) in map {
            match connections.len() {
                2 | 3 => {
                    ruled_out.insert(*id);
                }
                4 => {
                    if connections.iter().any(|c| map[c].len() == 3) {
                        next_ring.insert(*id);
                    }
                }
                _ => unreachable!("All nodes should have 2, 3, or 4 connections"),
            }
        }

        // Work inwards from the outer ring to find the centre light,
        // gradually excluding more and more lights as we go.

        while next_ring.len() > 1 {
            ruled_out.extend(next_ring.iter().copied());

            let new_ring: FxHashSet<LightId> = map
                .iter()
                .filter_map(|(id, connections)| {
                    if ruled_out.contains(id) {
                        None
                    } else if connections.overlaps_with(&next_ring) {
                        Some(*id)
                    } else {
                        None
                    }
                })
                .collect();

            next_ring = new_ring;
        }

        *next_ring.iter().next().unwrap()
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

    fn overlaps_with(&self, other: &FxHashSet<LightId>) -> bool {
        self.0.intersection(other).next().is_some()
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
    println!("{}", graph.find_centre());
}
