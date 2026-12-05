use rustc_hash::FxHashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MicrowaveCommand {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace { before: char, after: char },
    Oct,
    Backspace,
}

const BUTTONS: &[MicrowaveCommand] = &[
    MicrowaveCommand::Append(4),
    MicrowaveCommand::Replace {
        before: '0',
        after: '3',
    },
    MicrowaveCommand::Append(9),
    MicrowaveCommand::Multiply(6),
    MicrowaveCommand::Replace {
        before: '1',
        after: '9',
    },
    MicrowaveCommand::Divide(3),
    MicrowaveCommand::Backspace,
    MicrowaveCommand::Oct,
    MicrowaveCommand::Multiply(7),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct MicrowaveDisplay(u32);

impl MicrowaveDisplay {
    fn new(value: u32) -> Option<Self> {
        (value <= 9999).then_some(Self(value))
    }

    fn get(self) -> u32 {
        self.0
    }

    fn apply_button(self, button: MicrowaveCommand) -> Option<Self> {
        let Self(value) = self;

        match button {
            MicrowaveCommand::Append(digit) => Self::new(value * 10 + digit),
            MicrowaveCommand::Multiply(multiplier) => {
                value.checked_mul(multiplier).and_then(Self::new)
            }
            MicrowaveCommand::Divide(divisor) => Some(Self(value / divisor)),
            MicrowaveCommand::Replace { before, after } => {
                let replaced = value.to_string().replace(before, &after.to_string());
                Some(Self(replaced.parse().unwrap()))
            }
            MicrowaveCommand::Oct => format!("{value:o}").parse().ok().and_then(Self::new),
            MicrowaveCommand::Backspace => Some(Self(value / 10)),
        }
    }
}

fn main() {
    let mut unique_displays = FxHashSet::from_iter([MicrowaveDisplay(0)]);
    let mut states_to_explore = vec![MicrowaveDisplay(0)];

    while let Some(state) = states_to_explore.pop() {
        for &button in BUTTONS {
            if let Some(next_state) = state.apply_button(button)
                && unique_displays.insert(next_state)
            {
                states_to_explore.push(next_state);
            }
        }
    }

    println!(
        "{}",
        unique_displays
            .iter()
            .copied()
            .map(MicrowaveDisplay::get)
            .sum::<u32>()
    );
}
