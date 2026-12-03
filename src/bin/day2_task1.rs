use advent_of_code::read_input;

fn main() {
    const POSITION_COUNT: usize = 6;
    let input: String = read_input("./inputs/day2.txt");

    let positions: [char; POSITION_COUNT] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current_index: usize = 0;
    let mut total_distance: usize = 0;

    for next_pos in input.trim().chars() {
        let next_pos_index: usize = positions.iter().position(|&x| x == next_pos).unwrap();

        if current_index == next_pos_index {
            total_distance += POSITION_COUNT;
        } else if current_index < next_pos_index {
            total_distance += next_pos_index - current_index;
        } else {
            total_distance += POSITION_COUNT - (current_index - next_pos_index);
        }

        current_index = next_pos_index;
    }

    println!("{}", total_distance);
}