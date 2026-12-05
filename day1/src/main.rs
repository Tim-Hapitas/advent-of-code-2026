use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

const DATA_PATH: &str = "input_data/input.txt";

fn main() {
    let input = fs::read_to_string(DATA_PATH).expect("Should be able to read input file");
    let mut id_counts = get_id_counts(&input);

    let most_common_ids = most_common_ids(&mut id_counts);
    let least_common_ids = least_common_ids(&mut id_counts);

    let answer_part_1 =
        most_common_ids.0 as i64 * most_common_ids.1 as i64 * most_common_ids.2 as i64;
    println!("Part one answer is: {answer_part_1}");

    let answer_part_2 =
        least_common_ids.0 as i64 * least_common_ids.1 as i64 * least_common_ids.2 as i64;
    println!("Part two answer is: {answer_part_2}");
}

// gets the counts of all ids in the input
fn get_id_counts(input: &str) -> Vec<(i16, i64)> {
    let mut counts: HashMap<i16, i64> = HashMap::new();

    for line in input.lines() {
        let id: i16 = line
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("Failed to parse integer at line: {line}"));

        let _ = *counts
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1); // handles the default case of having not seen an id
    }

    counts.into_iter().collect()
}

// grab the 3 most common ids
fn most_common_ids(id_counts: &mut Vec<(i16, i64)>) -> (i16, i16, i16) {
    id_counts.select_nth_unstable_by_key(2, |&(_id, count)| Reverse(count));

    (id_counts[0].0, id_counts[1].0, id_counts[2].0)
}

// grab the 3 least common ids
fn least_common_ids(id_counts: &mut Vec<(i16, i64)>) -> (i16, i16, i16) {
    let index = id_counts.len() - 3;
    id_counts.select_nth_unstable_by_key(index, |&(_id, count)| Reverse(count));

    (
        id_counts[id_counts.len() - 1].0,
        id_counts[id_counts.len() - 2].0,
        id_counts[id_counts.len() - 3].0,
    )
}
