// This method was really simple but also i kind of feel dirty for using Counter so proper solution below:
use counter::Counter;

pub fn count_ids(input: &str) -> Counter<u64> {
    return input
        .lines()
        .map(|line| line.parse::<u64>().expect("NOT A VALID ID U FUQ"))
        .collect();
}

pub fn main(input: &str) -> u64 {
    let counts: Counter<u64> = count_ids(input);

    let result: u64 = counts
        .k_most_common_ordered(3)
        .into_iter()
        .map(|(id, _)| id)
        .product();

    println!("proper_main: {}", proper_main(input));

    return result;
}

use std::collections::HashMap;

pub fn proper_count_ids(input: &str) -> Vec<(u64, u64)> {
    let mut counts: HashMap<u64, u64> = HashMap::new();

    for line in input.lines() {
        let id: u64 = line.parse().expect("NOT A VALID ID U FUQ");
        *counts.entry(id).or_insert(0) += 1; // Increment the count for this ID and if not there yet insert with 0
    }

    let mut sorted: Vec<(u64, u64)> = counts.into_iter().collect();
    sorted.sort_by_key(|(_, count)| *count); // Sort by count in ascending order

    return sorted;
}

pub fn proper_main(input: &str) -> u64 {
    return proper_count_ids(input)
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .product();
}
