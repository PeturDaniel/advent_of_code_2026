use std::{
    cmp,
    fs::File,
    io::{BufRead, BufReader},
};

fn part_one(reader: BufReader<File>) {
    let mut grid: Vec<Vec<String>> = vec![];
    for line in reader.lines() {
        let new_line = line.unwrap();
        let mut new_row = vec![];
        for letter in new_line.chars() {
            new_row.push(letter.to_string());
        }
        grid.push(new_row);
    }

    let mut num_of_squares = 0;
    for left in 0..grid.len() * grid.len() {
        let left_col = left % grid.len();
        let left_row = left / grid.len();
        let n = cmp::min(grid.len() - left_row, grid.len() - left_col) - 1;
        for right in (left + grid.len() + 1..grid.len() * grid.len())
            .step_by(grid.len() + 1)
            .take(n)
        {
            let right_col = right % grid.len();
            let right_row = right / grid.len();
            // println!("{}{}", left, right);
            // println!(
            //     "{}{}{}{}",
            //     grid[left_row][left_col],
            //     grid[right_row][left_col],
            //     grid[left_row][right_col],
            //     grid[right_row][right_col]
            // );
            // println!(
            //     "{}{}{}{}{}{}{}{}",
            //     left_row, left_col, right_row, left_col, left_row, right_col, right_row, right_col
            // );
            if grid[left_row][left_col] == "#"
                && grid[right_row][left_col] == "#"
                && grid[left_row][right_col] == "#"
                && grid[right_row][right_col] == "#"
            {
                num_of_squares += 1;
            }
        }
    }
    println!("{:#?}", num_of_squares);
}

fn part_two(reader: BufReader<File>) {
    let mut grid: Vec<Vec<String>> = vec![];
    for line in reader.lines() {
        let new_line = line.unwrap();
        let mut new_row = vec![];
        for letter in new_line.chars() {
            new_row.push(letter.to_string());
        }
        grid.push(new_row);
    }

    let mut num_of_squares = 0;
    for left in 0..grid.len() * grid.len() {
        let left_col = left % grid.len();
        let left_row = left / grid.len();
        let n = cmp::min(grid.len() - left_row, grid.len() - left_col) - 1;
        for right in (left + grid.len() + 1..grid.len() * grid.len())
            .step_by(grid.len() + 1)
            .take(n)
        {
            let right_col = right % grid.len();
            let right_row = right / grid.len();
            for offset in 0..right_row - left_row {
                if grid[left_row][left_col + offset] == "#"
                    && grid[right_row - offset][left_col] == "#"
                    && grid[left_row + offset][right_col] == "#"
                    && grid[right_row][right_col - offset] == "#"
                {
                    num_of_squares += 1;
                }
            }
        }
    }
    println!("{:#?}", num_of_squares);
}

fn main() {
    let file = File::open("input.txt");
    let reader = BufReader::new(file.unwrap());
    part_one(reader);
    let file2 = File::open("input.txt");
    let reader2 = BufReader::new(file2.unwrap());
    part_two(reader2);
}
