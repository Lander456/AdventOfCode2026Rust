use std::collections::{BinaryHeap, HashMap};
use advent_of_code::read_input;

fn main() {
    let input = read_input("./inputs/day1.txt");

    let parsed_input: Vec<u16> = input.lines().map(|x| x.parse::<u16>().expect("Invalid value")).collect();

    let mut result: u32 = find_nth_most_frequent(&parsed_input, 1) as u32;
    println!("{}", result);

    for i in 2..4 {
        let val = find_nth_most_frequent(&parsed_input, i) as u32;
        println!("{}", val);
        result *= val;
    }

    println!("{}", result);
}

fn find_nth_most_frequent(input: &[u16], n: usize) -> u16 {
    let mut map: HashMap<u16, u16> = HashMap::new();

    for &value in input {
        *map.entry(value).or_insert(0) += 1;
    }

    let mut heap: BinaryHeap<u16> = map.values().copied().collect();
    let mut max = heap.pop().unwrap();

    for _i in 1..n {
        max = heap.pop().unwrap();
    }

    map.into_iter()
        .find_map(|(key, count)| if count == max { Some(key) } else { None })
        .unwrap()
}
