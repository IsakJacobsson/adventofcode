use std::fs;
use std::error::Error;
use std::collections::HashMap;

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

fn best_next(from: char, available_destinations: Vec<char>) -> (char, usize) {
    let mut best_distance = 0;
    let mut best_dest: char = 'r';

    for dest in available_destinations.iter() {
        let distance = distance(from, *dest);
        if distance > best_distance {
            best_distance = distance;
            best_dest = *dest;
        }
    }

    (best_dest, best_distance)
}

fn count_colors(program: &str) -> HashMap<char, i32> {
    let mut colors = HashMap::new();

    for c in program.chars() {
        colors.entry(c).and_modify(|n| *n += 1).or_insert(1);
    }

    colors
}

fn main() -> Result<(), Box<dyn Error>> {
    let program = fs::read_to_string("input.txt")?;
    let program = program.trim();

    let mut available_colors = count_colors(program);

    let mut total_distance: usize = 0;
    let mut last = 'r';

    while !available_colors.is_empty() {
        let (next, dist) = best_next(last, available_colors.clone().into_keys().collect());

        // Remove one occurrence of next
        available_colors.entry(next).and_modify(|n| *n -= 1);
        if *available_colors.get(&next).unwrap() == 0 {
            available_colors.remove(&next);
        }

        total_distance += dist;
        last = next;
    }

    println!("Part 2: {total_distance}");

    Ok(())
}
