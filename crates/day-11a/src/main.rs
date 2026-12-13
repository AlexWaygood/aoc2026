use std::str::FromStr;

struct Instruction {
    kind: InstructionKind,
    condition: Option<Condition>,
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        if let Some(cond) = &self.condition
            && !cond.evaluate(acc)
        {
            acc
        } else {
            self.kind.apply(acc)
        }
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

enum InstructionKind {
    Add(i64),
    Subtract(i64),
}

impl InstructionKind {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Self::Add(x) => acc + x,
            Self::Subtract(x) => x - acc,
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

impl Condition {
    fn evaluate(&self, acc: i64) -> bool {
        match self {
            Self::Lt(x) => acc < *x,
            Self::Gt(x) => acc > *x,
        }
    }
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

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-11.txt"
    ));
    let answer = input.lines().fold(2026, |acc, line| {
        Instruction::from_str(line).unwrap().apply(acc)
    });
    println!("{answer}");
}
