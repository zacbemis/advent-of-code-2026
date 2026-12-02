use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input.txt")?;
    let mut cur = 'r';
    let mut tot = 0;
    for c in input.trim().chars() {
        tot += go_next(cur, c);
        cur = c;
    }
    println!("{tot}");
    Ok(())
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
