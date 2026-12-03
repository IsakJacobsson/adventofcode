use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input.txt")?;
    let input = input.trim();
    let input = input.split('\n').collect::<Vec<_>>();
    let rows = input.len();
    let cols = input[0].len();
    let mut squares = 0;
    for r in 0..rows {
        for c in 0..cols {
            if input[r].chars().nth(c).unwrap() == '.' {
                continue;
            }
            let mut rplus = r + 1;
            let mut cplus = c + 1;
            while rplus < rows && cplus < cols {
                if input[rplus].chars().nth(cplus).unwrap() == '#' {
                    if input[rplus].chars().nth(c).unwrap() == '#' {
                        if input[r].chars().nth(cplus).unwrap() == '#' {
                            squares += 1;
                            println!("({c}, {r}), ({cplus}, {rplus})");
                        }
                    }
                }
                rplus += 1;
                cplus += 1;
            }
        }
    }
    println!("Part 1: {squares}");

    Ok(())
}
