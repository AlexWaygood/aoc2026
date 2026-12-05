use rustc_hash::FxHashMap;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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

    let mut all_waypoints: FxHashMap<Waypoint, i32> = FxHashMap::default();

    for char in input.chars() {
        let waypoint = Waypoint::try_from(char).unwrap();
        *all_waypoints.entry(waypoint).or_default() += 1;
    }

    let mut distance_travelled = all_waypoints[&Waypoint::Red] * 6;
    let mut position = Waypoint::Red;

    // input has ROYBV waypoints, no Gs.
    // the best order is RVBYO

    for waypoint in [Waypoint::Violet, Waypoint::Blue, Waypoint::Yellow, Waypoint::Orange] {
        let distance_to_go = position.distance_to(waypoint);
        distance_travelled += distance_to_go;
        distance_travelled += (all_waypoints[&waypoint] - 1) * 6;
        position = waypoint;
    }

    println!("Distance travelled: {distance_travelled}");
}
