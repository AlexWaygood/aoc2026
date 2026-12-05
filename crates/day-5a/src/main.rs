use itertools::Itertools;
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
    MicrowaveCommand::Oct,
    MicrowaveCommand::Multiply(7),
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
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct MicrowaveDisplay(u32);

impl MicrowaveDisplay {
    fn get(self) -> u32 {
        self.0
    }

    fn apply_button(self, button: MicrowaveCommand) -> Self {
        let Self(value) = self;

        match button {
            MicrowaveCommand::Append(digit) => Self(value * 10 + digit),
            MicrowaveCommand::Multiply(multiplier) => Self(value * multiplier),
            MicrowaveCommand::Divide(divisor) => Self(value / divisor),
            MicrowaveCommand::Replace { before, after } => {
                let replaced = value.to_string().replace(before, &after.to_string());
                Self(replaced.parse().unwrap())
            }
            MicrowaveCommand::Oct => Self(format!("{value:o}").parse().unwrap()),
            MicrowaveCommand::Backspace => Self(value / 10),
        }
    }
}

fn main() {
    let mut unique_displays = FxHashSet::from_iter([MicrowaveDisplay(0)]);

    for i in 1..=3 {
        let unique_this_round = std::iter::repeat_n(BUTTONS, i)
            .multi_cartesian_product()
            .map(|button_sequence| {
                button_sequence
                    .iter()
                    .fold(MicrowaveDisplay(0), |display, &&button| {
                        display.apply_button(button)
                    })
            });

        unique_displays.extend(unique_this_round);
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
