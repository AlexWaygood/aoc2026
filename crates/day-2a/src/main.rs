#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Waypoint {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl Waypoint {
    fn distance_to(self, other: Waypoint) -> i32 {
        if self == other {
            6
        } else {
            ((other as i32) - (self as i32)).rem_euclid(6)
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(()),
        }
    }
}

impl std::fmt::Display for Waypoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Waypoint::Red => "r",
            Waypoint::Orange => "o",
            Waypoint::Yellow => "y",
            Waypoint::Green => "g",
            Waypoint::Blue => "b",
            Waypoint::Violet => "v",
        };
        f.write_str(s)
    }
}

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-2.txt"
    ));

    let mut distance_travelled = 0;
    let mut position = Waypoint::Red;

    for char in input.chars() {
        let next_position = Waypoint::try_from(char).unwrap();
        let travelled_this_turn = position.distance_to(next_position);
        distance_travelled += travelled_this_turn;
        position = next_position;
    }

    println!("Distance travelled: {distance_travelled}");
}
