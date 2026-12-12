fn increment_algorithm(password: &mut Vec<char>, n: usize) {
    for i in (n..=(n * 2)).rev() {
        password.push(password[i]);
    }
}

fn solve(seed: &str, password_start: usize, password_length: usize) -> String {
    let required_length = password_start + password_length;

    let mut password: Vec<char> = seed.chars().collect();

    for n in 0.. {
        if password.len() >= required_length {
            break;
        }
        increment_algorithm(&mut password, n);
    }

    password[(password_start - 1)..(required_length - 1)]
        .iter()
        .collect()
}

fn main() {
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

    let result = solve(seed, password_start, password_length);
    println!("{result}");
}
