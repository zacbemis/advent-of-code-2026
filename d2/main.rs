use std::{error::Error, fs};

// roygbv

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input.txt")?;
    println!("{}", max_distance(input.trim()));
    Ok(())
}

fn max_distance(input: &str) -> i32 {
    let reordered = reorder(input.trim());
    let mut cur = 'r';
    let mut tot = 0;
    for c in reordered.chars() {
        tot += go_next(cur, c);
        cur = c;
    }
    tot
}

fn go_next(cur: char, c: char) -> i32 {
    let cur_num = get_num(cur);
    let c_num = get_num(c);
    if cur_num < c_num {
        c_num - cur_num
    } else {
        6 + c_num - cur_num
    }
}

fn get_num(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid"),
    }
}

fn reorder(input: &str) -> String {
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by_key(|c| (6 - get_num(*c)) % 6);
    chars.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_distance() {
        let cases = [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (input, expected) in cases {
            assert_eq!(max_distance(input), expected, "Input: {input}");
        }
    }
}
