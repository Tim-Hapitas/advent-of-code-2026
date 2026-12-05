use std::cmp::Reverse;
use std::{collections::HashMap, fs};

const DATA_PATH: &str = "input_data/input.txt";

fn step_size(start: isize, end: isize) -> isize {
    (end - start - 1).rem_euclid(6) + 1
}

fn extract_program(input: &str) -> Vec<char> {
    let program: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();
    program
}

fn main() {
    let input = fs::read_to_string(DATA_PATH).expect("Should be able to read input file");
    let colour_dict = build_colour_dict();
    let sort_weights = build_sort_weights(&colour_dict);
    let mut program = extract_program(&input);

    let answer_part_one = compute_distance(&program, &colour_dict);
    println!("Answer to part one is: {answer_part_one}");

    let answer_part_two = compute_rearranged_distance(&mut program, &sort_weights, &colour_dict);
    println!("Answer to part two is: {answer_part_two}");
}

fn compute_distance(program: &[char], colour_dict: &HashMap<char, isize>) -> usize {
    let mut distance: usize = 0;
    let mut current_pos: isize = 0;

    for waypoint in program {
        let next_pos = *colour_dict
            .get(&waypoint)
            .expect("all keys should be in the colour dict");

        distance += step_size(current_pos, next_pos) as usize;
        current_pos = next_pos;
    }

    distance
}

fn compute_rearranged_distance(
    program: &mut Vec<char>,
    sort_weights: &HashMap<char, isize>,
    colour_dict: &HashMap<char, isize>,
) -> usize {
    program.sort_unstable_by_key(|wp| {
        Reverse(
            sort_weights
                .get(wp)
                .expect("all keys should be in the weight map"),
        )
    });

    compute_distance(program, colour_dict)
}

fn build_colour_dict() -> HashMap<char, isize> {
    HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)])
}

fn build_sort_weights(colour_dict: &HashMap<char, isize>) -> HashMap<char, isize> {
    let mut sort_dict = colour_dict.clone();
    sort_dict.insert('r', 6);
    sort_dict
}
