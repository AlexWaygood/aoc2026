use std::collections::BTreeMap;

struct PasswordSolver {
    inner: BTreeMap<Range, Range>,
    seed: Box<[char]>,
    len: usize,
}

impl PasswordSolver {
    fn new(seed: &str) -> Self {
        Self {
            inner: BTreeMap::new(),
            seed: seed.chars().collect(),
            len: seed.len(),
        }
    }

    fn push(&mut self, range: Range) {
        self.inner.insert(range.starting_at(self.len), range);
        self.len += range.len();
    }

    fn len(&self) -> usize {
        self.len
    }
}

impl std::ops::Index<usize> for PasswordSolver {
    type Output = char;

    fn index(&self, index: usize) -> &Self::Output {
        if index < self.seed.len() {
            return &self.seed[index];
        }

        let (key, value) = self
            .inner
            .iter()
            .rev()
            .find(|(k, _)| k.start <= index)
            .unwrap();

        key.iter()
            .zip(value.iter().rev())
            .find(|(k, _)| *k == index)
            .map(|(_, v)| &self[v])
            .unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Range {
    start: usize,
    end: usize,
}

impl Range {
    fn len(&self) -> usize {
        self.end - self.start
    }

    fn starting_at(self, start: usize) -> Self {
        Self {
            start,
            end: start + self.len(),
        }
    }

    fn iter(&self) -> std::ops::Range<usize> {
        self.start..self.end
    }
}

impl From<std::ops::Range<usize>> for Range {
    fn from(r: std::ops::Range<usize>) -> Self {
        Self {
            start: r.start,
            end: r.end,
        }
    }
}

impl From<std::ops::RangeInclusive<usize>> for Range {
    fn from(r: std::ops::RangeInclusive<usize>) -> Self {
        Self {
            start: *r.start(),
            end: *r.end() + 1,
        }
    }
}

fn solve(seed: &str, password_start: usize, password_length: usize) -> String {
    const NOTIFICATION_INTERVAL: usize = 100_000_000;

    let password_start = password_start + 100_000_000_000_000;
    let required_length = password_start + password_length;

    let mut password = PasswordSolver::new(seed);
    let mut next_notification = NOTIFICATION_INTERVAL;

    for n in 0.. {
        let password_len = password.len();

        if password_len >= next_notification {
            #[expect(clippy::cast_precision_loss)]
            let progress = password_len as f64 / required_length as f64;
            println!("Progress: {:.2}%", progress * 100.0);
            next_notification += NOTIFICATION_INTERVAL;
        }

        if password_len >= required_length {
            break;
        }

        password.push((n..=(n * 2)).into());
    }

    let mut solved_password = String::new();

    for i in (password_start - 1)..(required_length - 1) {
        solved_password.push(password[i]);
    }

    solved_password
}

fn parse_input() -> (&'static str, usize, usize) {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-8.txt"
    ));

    let lines: Vec<&str> = input.lines().collect();
    let [first, second, third] = lines.as_slice() else {
        panic!("Unexpected number of lines");
    };

    let (_, seed) = first.split_once(' ').unwrap();

    let (_, password_start) = second.split_once(": ").unwrap();
    let password_start: usize = password_start.parse().unwrap();

    let (_, password_length) = third.split_once(": ").unwrap();
    let password_length: usize = password_length.parse().unwrap();

    (seed, password_start, password_length)
}

fn main() {
    let (seed, password_start, password_length) = parse_input();
    let result = solve(seed, password_start, password_length);
    println!("{result}");
}
