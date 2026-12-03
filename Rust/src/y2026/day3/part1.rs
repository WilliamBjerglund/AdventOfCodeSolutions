use std::collections::HashSet;

pub fn main(input: &str) -> u32 {
    let mut trees: HashSet<(u32, u32)> = HashSet::new();
    let mut width: u32 = 0;
    let mut height: u32 = 0;
    let mut count: u32 = 0;

    // we want to parse the input and store the coords of all trees we can make.
    for (y, line) in input.lines().enumerate() {
        width = line.len() as u32;
        height += 1;

        for (x, cell) in line.bytes().enumerate() {
            if cell == b'#' {
                trees.insert((x as u32, y as u32));
            }
        }
    }

    // Now we go to the algorithm since we are thinking in trees we can treat all trees as starting in the left top corner of a potential square.
    for &(x, y) in &trees {
        // find largest possible square with this setup.
        let max_size = (width - x - 1).min(height - y - 1);

        // check all possible
        for size in 1..=max_size {
            if trees.contains(&(x + size, y))
                && trees.contains(&(x, y + size))
                && trees.contains(&(x + size, y + size))
            {
                count += 1;
            }
        }
    }

    count
}
