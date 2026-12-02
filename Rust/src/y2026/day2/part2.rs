pub fn main(input: &str) -> i32 {
    let mut current: i32 = 0;
    let mut total: i32 = 0;

    // Reverse order because with red as first to prioritize we get the longest possible distance.
    for color in "oygbvr".chars().rev() {
        let count: i32 = input.matches(color).count() as i32;

        if count == 0 {
            continue;
        }

        // now we go back to find the actual position of the color.
        let next: i32 = "roygbv".find(color).unwrap() as i32;

        total += (next - current + 5) % 6 + 1 + (count - 1) * 6;
        current = next;
    }

    return total;
}
