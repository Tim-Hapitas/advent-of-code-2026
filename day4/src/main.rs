use std::fs;

const DATA_PATH: &str = "input_data/input.txt";

fn main() {
    let input = fs::read_to_string(DATA_PATH).expect("Should be able to read input file");

    let answer_part_one = total_instructons(&input, false);
    println!("Answer to part one is: {}", answer_part_one);

    let answer_part_two = total_instructons(&input, true);
    println!("Answer to part two is: {}", answer_part_two);
}

fn compute_fewest_instructions(barcode: &[char]) -> usize {
    let mut smallest_seq: usize = 0;

    let length = barcode.len();
    'outer: for seq_len in 1..length + 1 {
        for pos in 0..length {
            if barcode[pos] == '?' {
                continue;
            }
            let mut ref_pos = pos % seq_len;
            while barcode[ref_pos] == '?' {
                ref_pos += seq_len;
            }
            if barcode[pos] != barcode[ref_pos] {
                continue 'outer;
            }
        }
        smallest_seq = seq_len;
        break;
    }
    smallest_seq
}

fn total_instructons(input: &str, is_single: bool) -> usize {
    if is_single {
        let single_barcode: Vec<char> = input.replace(['\r', '\n'], "").chars().collect();
        return compute_fewest_instructions(&single_barcode);
    }

    input
        .lines()
        .map(|line| line.trim())
        .map(|line| {
            let barcode: Vec<char> = line.chars().collect();
            compute_fewest_instructions(&barcode)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_one() {
        let input = "rgbrgbrgbr";
        let answer = total_instructons(input, false);
        assert_eq!(answer, 3)
    }

    #[test]
    fn example_two() {
        let input = "?rv";
        let answer = total_instructons(input, false);
        assert_eq!(answer, 2)
    }

    #[test]
    fn example_three() {
        let input = "?o??v???y";
        let answer = total_instructons(input, false);
        assert_eq!(answer, 5)
    }

    #[test]
    fn example_four() {
        let input = "??bg?v??";
        let answer = total_instructons(input, false);
        assert_eq!(answer, 4)
    }

    #[test]
    fn example_five() {
        let input = "??b?????";
        let answer = total_instructons(input, false);
        assert_eq!(answer, 1)
    }

    #[test]
    fn example_six() {
        let input = "???";
        let answer = total_instructons(input, false);
        assert_eq!(answer, 1)
    }

    #[test]
    fn example_seven() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        let answer = total_instructons(input, true);
        assert_eq!(answer, 16)
    }
}
