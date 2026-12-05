use std::fs;
use std::ops::Add;

const DATA_PATH: &str = "input_data/input.txt";

fn main() {
    let input = fs::read_to_string(DATA_PATH).expect("Should be able to read input file");
    let forest_grid = ForestGrid::from_input(&input);

    let answer_part_one = count_squares_part_one(&forest_grid);
    println!("Answer to part one is: {answer_part_one}");

    let answer_part_two = count_squares_part_two(&forest_grid);
    println!("Answer to part two is: {answer_part_two}");
}

// PART 1
fn count_squares_part_one(grid: &ForestGrid) -> usize {
    let mut scratch = Vec::with_capacity(grid.columns);

    let mut square_count: usize = 0;

    for row in 0..grid.rows {
        scratch.clear();
        // this grabs the indices in the grid where there are trees on this row
        scratch.extend(
            grid.get_row(row)
                .iter()
                .enumerate()
                .filter_map(|(i, &grid_val)| (grid_val == 1).then_some(i)),
        );

        // search through all unique tree pairs on this row and check if they form a sqaure
        for (i, &corner_1) in scratch.iter().enumerate() {
            for &corner_2 in scratch[i + 1..].iter() {
                let d = corner_2 - corner_1;
                if row + d >= grid.rows {
                    break;
                }

                let corner_3 = grid.get(row + d, corner_1);
                let corner_4 = grid.get(row + d, corner_2);

                if corner_3 != 1 || corner_4 != 1 {
                    continue;
                }

                square_count += 1;
            }
        }
    }

    square_count
}

// PART 2
fn count_squares_part_two(grid: &ForestGrid) -> usize {
    let rows = grid.rows as isize;
    let columns = grid.rows as isize;
    let mut square_count: usize = 0;

    for i in 0..rows {
        for j in 0..columns {
            let corner_1 = Vec2d::new(j, i);
            if !grid.is_tree_at(corner_1) {
                continue;
            }

            // build position vectors with origin at the current tree to search for a potential square.
            // im only looking to the right and on or below the current row in the grid so i dont double count stuff
            for delta_y in 0..rows - 1 {
                for delta_x in 1..columns - j {
                    let side_1 = Vec2d::new(delta_x, delta_y);
                    let corner_2 = corner_1 + side_1;
                    if !grid.is_tree_at(corner_2) {
                        continue;
                    }

                    // build the orthogonal vector to the above one
                    let side_2 = side_1.find_orthogonal();
                    let corner_3 = corner_1 + side_2;
                    let corner_4 = corner_2 + side_2;

                    if grid.is_tree_at(corner_3) && grid.is_tree_at(corner_4) {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

// this is for part 2, very brute force
#[derive(Clone, Copy)]
struct Vec2d {
    x: isize,
    y: isize,
}

impl Add for Vec2d {
    type Output = Vec2d;

    fn add(self, rhs: Vec2d) -> Vec2d {
        Vec2d {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Vec2d {
    fn new(x: isize, y: isize) -> Vec2d {
        Self { x, y }
    }

    fn find_orthogonal(&self) -> Vec2d {
        let new_x = -1 * self.y;
        let new_y = self.x;

        Self { x: new_x, y: new_y }
    }
}

struct ForestGrid {
    rows: usize,    // i
    columns: usize, // j
    data: Vec<u8>,  // stored in a flat slice for efficiency, im using linear algebra style indexing
}

impl ForestGrid {
    fn from_input(input: &str) -> ForestGrid {
        let mut grid_data: Vec<u8> = Vec::new();
        let mut rows: usize = 0;
        let mut columns: usize = 0;

        for line in input.lines().filter(|l| !l.is_empty()).map(str::trim) {
            if rows == 0 {
                columns = line.len();
            }
            grid_data.extend(line.chars().map(|c| match c {
                '#' => 1,
                '.' => 0,
                _ => panic!("Unexpected character: {}", c),
            }));
            rows += 1;
        }

        Self {
            rows,
            columns,
            data: grid_data,
        }
    }

    fn get(&self, row_idx: usize, col_idx: usize) -> u8 {
        let flat_idx = self.grid_to_flattened_idx(row_idx, col_idx);
        self.data[flat_idx]
    }

    fn get_row(&self, row_idx: usize) -> &[u8] {
        &self.data[row_idx * self.columns..(row_idx + 1) * self.columns]
    }

    // lil helper for part 2
    fn is_tree_at(&self, grid_pos: Vec2d) -> bool {
        if grid_pos.x < 0 || grid_pos.y < 0 {
            return false;
        }

        let (row_idx, col_idx) = (grid_pos.y as usize, grid_pos.x as usize);
        row_idx < self.rows && col_idx < self.columns && self.get(row_idx, col_idx) == 1
    }

    fn grid_to_flattened_idx(&self, row_idx: usize, col_idx: usize) -> usize {
        col_idx + row_idx * self.columns
    }
}
