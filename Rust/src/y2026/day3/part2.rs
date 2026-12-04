/*
This is functionally very hard to understand at first we are adding rotations now.

My idea here is to think about the fact we use hashsets in my solution.
If we think about having 2 hash trees A and B it gives us a vector from A to B and to find the rest of the corners we just rotate 90 degrees.
So we would have something like:
A = x1              Y1
B = x2              Y2
C = x1 - delta_y    y1 + delta_x
D = x2 - delta_y    y2 + delta_x
*/

use std::collections::HashSet;

pub fn main(input: &str) -> u32 {
    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    let mut coords: Vec<(i32, i32)> = Vec::new();
    let height = input.lines().count() as i32;
    let mut count: u32 = 0;

    // parse input store coords again of all trees.
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.bytes().enumerate() {
            if c == b'#' {
                trees.insert((x as i32, y as i32));
                coords.push((x as i32, y as i32));
            }
        }
    }

    // check pairs of trees.
    for (i, &(x1, y1)) in coords.iter().enumerate() {
        for &(x2, y2) in &coords[i + 1..] {
            let delta_y = y2 - y1;

            if delta_y > x1 {
                break;
            }

            if x2 <= x1 {
                continue;
            }

            let delta_x = x2 - x1;

            if y2 + delta_x >= height {
                continue;
            }

            // rotate 90 degrees to find the other two corners.
            if trees.contains(&(x1 - delta_y, y1 + delta_x))
                && trees.contains(&(x2 - delta_y, y2 + delta_x))
            {
                count += 1;
            }
        }
    }

    count
}
