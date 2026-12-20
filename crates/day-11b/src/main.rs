use std::str::FromStr;

use itertools::Either;

struct Instruction {
    kind: InstructionKind,
    condition: Option<Condition>,
}

impl Instruction {
    fn reverse(&self, result: Range) -> impl Iterator<Item = Range> {
        let (skipped, reversed) = match &self.condition {
            Some(Condition::Lt(bound)) => (
                result.above(*bound),
                self.kind.reverse(result).below(*bound),
            ),
            Some(Condition::Gt(bound)) => (
                result.below(*bound + 1),
                self.kind.reverse(result).above(*bound + 1),
            ),
            None => return Either::Left(std::iter::once(self.kind.reverse(result))),
        };

        Either::Right(skipped.into_iter().chain(reversed))
    }
}

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some(("acc", rest)) = s.split_once(" = ") else {
            return Err(());
        };
        let instruction = match rest.split_once(" if ") {
            Some((kind, condition)) => Instruction {
                kind: kind.parse()?,
                condition: Some(condition.parse()?),
            },
            None => Instruction {
                kind: rest.parse()?,
                condition: None,
            },
        };
        Ok(instruction)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InstructionKind {
    Add(i64),
    Subtract(i64),
}

impl InstructionKind {
    fn reverse(&self, result: Range) -> Range {
        match self {
            Self::Add(x) => result - *x,
            Self::Subtract(x) => *x - result,
        }
    }
}

impl FromStr for InstructionKind {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: smallvec::SmallVec<[&str; 3]> = s.split_whitespace().collect();
        match parts.as_slice() {
            ["acc", "+", x] => x.parse().map(Self::Add).map_err(|_| ()),
            [x, "-", "acc"] => x.parse().map(Self::Subtract).map_err(|_| ()),
            _ => Err(()),
        }
    }
}

enum Condition {
    Lt(i64),
    Gt(i64),
}

impl FromStr for Condition {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: smallvec::SmallVec<[&str; 3]> = s.split_whitespace().collect();
        match parts.as_slice() {
            ["acc", "<", x] => x.parse().map(Self::Lt).map_err(|_| ()),
            ["acc", ">", x] => x.parse().map(Self::Gt).map_err(|_| ()),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Range {
    start: i64,
    end: i64,
}

impl Range {
    fn below(mut self, bound: i64) -> Option<Self> {
        self.end = self.end.min(bound);
        if self.is_empty() { None } else { Some(self) }
    }

    fn above(mut self, bound: i64) -> Option<Self> {
        self.start = self.start.max(bound);
        if self.is_empty() { None } else { Some(self) }
    }

    fn len(&self) -> i64 {
        self.end - self.start
    }

    fn is_empty(&self) -> bool {
        self.start >= self.end
    }
}

impl std::fmt::Display for Range {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}

impl std::ops::Sub<i64> for Range {
    type Output = Self;

    fn sub(self, rhs: i64) -> Self::Output {
        let Range { start, end } = self;
        Self {
            start: start - rhs,
            end: end - rhs,
        }
    }
}

impl std::ops::Sub<Range> for i64 {
    type Output = Range;

    fn sub(self, rhs: Range) -> Self::Output {
        let Range { start, end } = rhs;
        Range {
            start: self - end + 1,
            end: self - start + 1,
        }
    }
}

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-11.txt"
    ));
    let instructions: Vec<Instruction> = input
        .lines()
        .map(|line| Instruction::from_str(line).unwrap())
        .collect();

    let mut answers: Vec<Range> = vec![Range {
        start: 2026,
        end: 2027,
    }];

    for (i, instruction) in instructions.iter().rev().enumerate() {
        println!("{}: {}", i, answers.len());

        if instruction.condition.is_some() {
            let mut new_answers: Vec<Range> = answers
                .iter()
                .flat_map(|&answer| instruction.reverse(answer))
                .collect();

            new_answers.sort_unstable_by_key(|range| range.start);
            new_answers.dedup_by(|next, current| {
                if next.start > current.end {
                    return false;
                }
                current.end = current.end.max(next.end);
                true
            });

            answers = new_answers;
        } else {
            answers = answers
                .iter()
                .map(|&answer| instruction.kind.reverse(answer))
                .collect();
        }
    }

    let answer: i64 = answers.iter().map(Range::len).sum();
    println!("{answer}");
}
