pub fn main(input: &str) -> i32 {
    let mut current: i32 = 0;
    let mut total: i32 = 0;

    for color in input.trim().chars() {
        let next: i32 = "roygbv".find(color).unwrap() as i32;

        total += (next - current + 5) % 6 + 1;
        current = next;
    }
    return total;
}
