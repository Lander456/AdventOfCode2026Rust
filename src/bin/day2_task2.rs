use std::collections::HashMap;
use advent_of_code::read_input;

fn main() {
    const POSITIONS: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

    let input: String = read_input("./inputs/day2.txt");
    let mut parsed_input: HashMap<char, u16> = HashMap::new();
    let mut total_steps: u16 = 0;

    for character in input.trim().chars() {
        *parsed_input.entry(character).or_insert(0) += 1;
    }

    for character in POSITIONS {
        if !parsed_input.contains_key(&character) {
            total_steps -= 1;
            continue;
        }

        let mut position_count = parsed_input.remove(&character).unwrap();
        if character != 'r' {
            position_count -= 1;
        }

        total_steps += position_count * 6_u16;
        total_steps += 5_u16;

        if parsed_input.is_empty() {
            total_steps -= 5;
            break;
        }
    }

    println!("Total steps: {}", total_steps);
}