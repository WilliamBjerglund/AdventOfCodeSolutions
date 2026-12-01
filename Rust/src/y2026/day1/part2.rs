use super::part1::{count_ids, proper_count_ids};
use counter::Counter;

pub fn main(input: &str) -> u64 {
    let counts: Counter<u64> = count_ids(input);

    let result: u64 = counts
        .k_most_common_ordered(counts.len())
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .product();

    println!("proper_main2: {}", proper_main(input));

    return result;
}

pub fn proper_main(input: &str) -> u64 {
    return proper_count_ids(input)
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product();
}
