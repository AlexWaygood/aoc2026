use std::{
    borrow::Borrow,
    num::ParseFloatError,
    ops::{DivAssign, Mul, Neg, SubAssign},
    rc::Rc,
    str::FromStr,
};

use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use thiserror::Error;

/// Anything smaller than this is treated as 0.0 to avoid floating-point dust.
const ZERO_TOLERANCE: f64 = 1e-12;

struct SimultaneousEquations {
    /// The column index of the `x` variable we're trying to solve for.
    x_index: usize,

    // Invariant: every `Equation` has `coefficients` of the same length as the number of variables in `variable_map`
    equations: Vec<Equation>,
}

impl SimultaneousEquations {
    fn solve_x(mut self) -> Coordinate {
        let num_variables = self.equations[0].coefficients.len();
        let mut active_row = 0;
        let mut x_row = 0;

        for variable_index in 0..num_variables {
            // 1. Find the equation with the largest value for the current variable
            let Some(best_row) = self.find_best_pivot_row(active_row, variable_index) else {
                continue; // This variable is 0 in all remaining equations
            };

            // 2. Move that equation into our active working position
            self.equations.swap(active_row, best_row);

            // 3. Scale the active equation so this variable's coefficient becomes 1.0
            let pivot_value = self.equations[active_row].coefficients[variable_index];
            self.equations[active_row].scale_by(pivot_value);

            // 4. Eliminate this variable from every other equation
            let pivot_equation = self.equations[active_row].clone();
            for (row_index, equation) in self.equations.iter_mut().enumerate() {
                if row_index != active_row {
                    let factor = equation.coefficients[variable_index];
                    equation.subtract_multiple_of(&pivot_equation, factor);
                }
            }
            if variable_index == self.x_index {
                x_row = active_row;
            }

            active_row += 1;
        }

        self.equations[x_row].result
    }

    fn find_best_pivot_row(&self, start_row: usize, var_index: usize) -> Option<usize> {
        (start_row..self.equations.len())
            .filter(|&row_index| {
                self.equations[row_index].coefficients[var_index].abs() > ZERO_TOLERANCE
            })
            .max_by(|&r1, &r2| {
                let v1 = self.equations[r1].coefficients[var_index].abs();
                let v2 = self.equations[r2].coefficients[var_index].abs();
                v1.total_cmp(&v2)
            })
    }
}

#[derive(Clone)]
struct Equation {
    coefficients: Vec<f64>,
    result: Coordinate,
}

impl Equation {
    /// Divides every term in the equation by `divisor` so the target variable becomes `1.0`.
    fn scale_by(&mut self, divisor: f64) {
        for coefficient in &mut self.coefficients {
            *coefficient /= divisor;
        }
        self.result /= divisor;
    }

    /// Subtracts `multiple * other` from this equation to cancel out a variable.
    fn subtract_multiple_of(&mut self, other: &Equation, multiple: f64) {
        // fast path for the common case where the variable is simply not present in this equation.
        // Exact equality is appropriate here: skipping small nonzero faxctors can change the answer.
        if multiple == 0.0 {
            return;
        }

        for (target, &source) in self.coefficients.iter_mut().zip(&other.coefficients) {
            *target -= multiple * source;
        }

        self.result -= other.result * multiple;
    }

    fn from_line_info(
        line_info: &LineInfo,
        variable_map: &FxHashMap<LocationId, usize>,
        required_columns: usize,
    ) -> Self {
        let mut coefficients = vec![0.0; required_columns];
        let LineInfo(location, kind) = line_info;
        let location_index = variable_map[location];

        let result = match kind {
            LineInfoKind::Solved(coordinate) => {
                coefficients[location_index] = 1.0;
                *coordinate
            }
            LineInfoKind::RelativeTo { offset, base } => {
                // relative-to => "x is <offset> from <base>"
                //             => "base + offset = x"
                //             => "base - x = -offset"
                //             => base has coefficient 1, x has coefficient -1, result is -offset
                let base_index = variable_map[base];
                coefficients[location_index] = -1.0;
                coefficients[base_index] = 1.0;
                -*offset
            }
            LineInfoKind::HalfwayBetween { first, second } => {
                // halfway-between => "x is halfway between first and second"
                //                  => "x = (first + second) / 2"
                //                  => "2x = first + second"
                //                  => "2x - first - second = 0"
                //                  => x has coefficient 2, first has coefficient -1, second has coefficient -1, result is 0
                let first_index = variable_map[first];
                let second_index = variable_map[second];
                coefficients[location_index] = 2.0;
                coefficients[first_index] = -1.0;
                coefficients[second_index] = -1.0;
                Coordinate::default()
            }
        };

        Equation {
            coefficients,
            result,
        }
    }
}

impl FromStr for SimultaneousEquations {
    type Err = ParseGraphError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut variable_map: FxHashMap<LocationId, usize> = FxHashMap::default();

        let mut register_variable = |id: &LocationId| {
            let current_variable_number = variable_map.len();

            // `id` is cheaply clonable since `LocationId` wraps an `Rc<str>`
            variable_map
                .entry(id.clone())
                .or_insert(current_variable_number);
        };

        let mut lines = Vec::new();

        for (index, line) in s.lines().enumerate() {
            let LineInfo(id, description) = line.parse().map_err(|kind| ParseGraphError {
                line_number: index + 1,
                kind,
            })?;

            register_variable(&id);

            match &description {
                LineInfoKind::Solved(_) => {}
                LineInfoKind::RelativeTo { base, .. } => register_variable(base),
                LineInfoKind::HalfwayBetween { first, second } => {
                    register_variable(first);
                    register_variable(second);
                }
            }

            lines.push(LineInfo(id, description));
        }

        let required_columns = variable_map.len();

        let equations = lines
            .iter()
            .map(|line| Equation::from_line_info(line, &variable_map, required_columns))
            .collect();

        Ok(SimultaneousEquations {
            x_index: variable_map["X"],
            equations,
        })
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
            [coordinates, "from", id] => LineInfoKind::RelativeTo {
                offset: coordinates
                    .parse()
                    .map_err(ParseGraphErrorKind::InvalidRelativeCoordinateOffset)?,
                base: id
                    .parse()
                    .map_err(ParseGraphErrorKind::InvalidRelativeCoordinateStart)?,
            },
            ["between", first, "and", second] => LineInfoKind::HalfwayBetween {
                first: first
                    .parse()
                    .map_err(ParseGraphErrorKind::InvalidHalfwayBetweenStart)?,
                second: second
                    .parse()
                    .map_err(ParseGraphErrorKind::InvalidHalfwayBetweenEnd)?,
            },
            _ => return Err(ParseGraphErrorKind::UnexpectedDescriptionContents),
        };

        Ok(LineInfo(id, description))
    }
}

#[derive(Debug)]
enum LineInfoKind {
    Solved(Coordinate),
    RelativeTo {
        offset: Coordinate,
        base: LocationId,
    },
    HalfwayBetween {
        first: LocationId,
        second: LocationId,
    },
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

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct LocationId(Rc<str>);

impl LocationId {
    fn new(s: &str) -> Self {
        Self(Rc::from(s))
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

impl Borrow<str> for LocationId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Error)]
enum ParseLocationError {
    #[error("LocationId cannot be an empty string")]
    EmptyLocation,
    #[error("LocationId must be only uppercase alphabetic characters: got {0}")]
    UnexpectedCharacters(Box<str>),
}

#[derive(Debug, Clone, Copy, Default)]
struct Coordinate {
    x: f64,
    y: f64,
}

impl Neg for Coordinate {
    type Output = Self;

    fn neg(self) -> Self::Output {
        let Coordinate { x, y } = self;
        Coordinate { x: -x, y: -y }
    }
}

// Allows: `coord_a -= coord_b`
impl SubAssign for Coordinate {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

// Allows: `coord * scalar` (e.g., `pivot.result * factor`)
impl Mul<f64> for Coordinate {
    type Output = Self;

    fn mul(self, scalar: f64) -> Self::Output {
        Self {
            x: self.x * scalar,
            y: self.y * scalar,
        }
    }
}

// Allows: `eq.result /= pivot`
impl DivAssign<f64> for Coordinate {
    fn div_assign(&mut self, scalar: f64) {
        self.x /= scalar;
        self.y /= scalar;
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

#[derive(Debug, Error)]
enum ParseCoordinateError {
    #[error("invalid x coordinate: {0}")]
    InvalidX(ParseFloatError),
    #[error("invalid y coordinate: {0}")]
    InvalidY(ParseFloatError),
    #[error("Expected a comma delimiter between x and y coordinates")]
    MissingComma,
}

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-7.txt"
    ));

    let equations: SimultaneousEquations = input.parse().unwrap();
    println!("{}", equations.solve_x());
}
