use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use advent_of_code::read_input;

fn main() {
    let input = read_input("./inputs/day1.txt");

    let parsed_input: Vec<u16> = input
        .lines()
        .map(|x| x.parse::<u16>().expect("Invalid value"))
        .collect();

    let mut result: u32 = find_nth_least_frequent(&parsed_input, 1) as u32;

    for i in 2..4 {
        let val = find_nth_least_frequent(&parsed_input, i) as u32;
        result *= val;
    }

    println!("{}", result);
}

fn find_nth_least_frequent(input: &[u16], n: usize) -> u16 {
    let mut map: HashMap<u16, u16> = HashMap::new();

    for &value in input {
        *map.entry(value).or_insert(0) += 1;
    }

    let mut heap: BinaryHeap<(Reverse<u16>, u16)> = map
        .into_iter()
        .map(|(key, count)| (Reverse(count), key))
        .collect();

    for _i in 1..n {
        heap.pop().expect("Heap is empty");
    }

    heap.pop().expect("Heap is empty").1
}