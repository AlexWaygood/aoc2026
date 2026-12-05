use indexmap::IndexMap;
use rustc_hash::FxBuildHasher;

fn main() {
    let input = include_str!(concat!(
        std::env!("CARGO_MANIFEST_DIR"),
        "/../../inputs/day-1.txt"
    ));

    let mut ids_by_count: IndexMap<u16, u16, FxBuildHasher> = IndexMap::default();

    for line in input.lines() {
        let id: u16 = line.parse().unwrap();
        *ids_by_count.entry(id).or_default() += 1;
    }

    ids_by_count.sort_unstable_by(|_, v1, _, v2|v1.cmp(v2));

    let mut answer = 1;

    for (id, _) in ids_by_count.iter().take(3) {
        answer *= u32::from(*id);
    }

    println!("{answer}");
}
