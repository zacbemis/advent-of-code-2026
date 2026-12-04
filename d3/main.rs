use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input.txt")?;
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let mut count = 0;

    for (i, line) in grid.iter().enumerate() {
        for (j, &c) in line.iter().enumerate() {
            if c != '#' {
                continue;
            }
            for (r, row) in grid.iter().enumerate().skip(i) {
                for (k, &next) in row.iter().enumerate().skip(j + 1) {
                    if next != '#' {
                        continue;
                    }

                    let dr = r - i;
                    let dc = k - j;

                    if dr > j || r + dc >= grid.len() {
                        continue;
                    }

                    if grid[i + dc][j - dr] == '#' && grid[r + dc][k - dr] == '#' {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("{count}");
    Ok(())
}
