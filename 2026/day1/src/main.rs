use std::fs::File;
use std::io::prelude::*;
use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    // Remove the last newline in order to split correctly
    contents.remove(contents.len()-1);

    let mut counter = HashMap::new();

    for num in contents.split('\n') {
        let n: i32 = num.parse().unwrap_or_default();
        counter.entry(n).and_modify(|n| *n += 1).or_insert(1);
    }

    let mut c: Vec<(i32, i32)> = counter.iter().map(|(x,y)| (*x,*y)).collect();

    c.sort_by_key(|(_,y)| *y);

    c.reverse();

    let res = c[0].0 * c[1].0 * c[2].0;

    println!("Part 1: {res}");

    // part 2

    c.reverse();

    let res = c[0].0 * c[1].0 * c[2].0;

    println!("Part 2: {res}");

    Ok(())
}
