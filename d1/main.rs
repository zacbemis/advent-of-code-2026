use std::{
    collections::{BinaryHeap, HashMap},
    error::Error,
    fs,
};

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input.txt")?;

    let mut hm: HashMap<usize, usize> = HashMap::new();

    for line in input.lines() {
        *hm.entry(line.parse::<usize>()?).or_default() += 1;
    }

    let mut heap = BinaryHeap::new();

    for (key, num) in hm {
        heap.push((num, key));

        if heap.len() > 3 {
            heap.pop();
        }
    }

    if heap.len() < 3 {
        return Err("Not enough elements".into());
    }

    let res: usize = heap.into_iter().map(|(_, key)| key).product();

    println!("{res}");

    Ok(())
}
