use std::fs;
use std::error::Error;

fn next(current: char) -> char {
    match current {
        'r' => 'o',
        'o' => 'y',
        'y' => 'g',
        'g' => 'b',
        'b' => 'v',
        'v' => 'r',
        _ => panic!("Unknown current position")
    }
}

fn distance(mut from: char, to: char) -> usize {
    if from == to {
        return 6;
    }

    let mut res: usize = 0;
    while from != to {
        res += 1;
        from = next(from);
    }

    res
}

fn main() -> Result<(), Box<dyn Error>> {
    let program = fs::read_to_string("input.txt")?;
    let program = program.trim();

    let mut total_distance: usize = 0;
    let mut last = 'r';

    for c in program.chars() {
        total_distance += distance(last, c);
        last = c;
    }

    println!("Part 1: {total_distance}");

    Ok(())
}
