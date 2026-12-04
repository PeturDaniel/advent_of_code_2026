use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn part_one(reader: BufReader<File>) {
    let color_vec = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    for line in reader.lines() {
        let string: String = line.unwrap().parse().unwrap();
        let mut count: u32 = 0;
        let mut idx: usize = 0;
        // roygbv
        for letter in string.chars() {
            idx += 1;
            idx %= 6;
            count += 1;
            while color_vec[idx] != letter {
                idx += 1;
                idx %= 6;
                count += 1;
            }
        }

        println!("Part one answer is: {}", count);
    }
}

fn part_two(reader: BufReader<File>) {
    let color_vec = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    for line in reader.lines() {
        let string: String = line.unwrap().parse().unwrap();
        let mut idx: i32 = 0;
        let mut sorted_string: String = Default::default();
        let mut counter = 0;
        loop {
            for letter in string.chars() {
                if letter == color_vec[idx as usize] {
                    sorted_string.push_str(&letter.to_string());
                }
            }

            idx -= 1;
            idx = (idx + 6) % 6;
            counter += 1;
            if counter == 6 {
                break;
            }
        }

        let mut count = 0;
        let mut idx = 0;
        for letter in sorted_string.chars() {
            idx += 1;
            idx %= 6;
            count += 1;
            while color_vec[idx] != letter {
                idx += 1;
                idx %= 6;
                count += 1;
            }
        }

        println!("Part two answer is: {}", count);

        println!("sorted string: {:#?}", sorted_string);
    }
}

fn main() {
    let file = File::open("input.txt");
    let file2 = File::open("input.txt");
    let reader = BufReader::new(file.unwrap());
    let reader2 = BufReader::new(file2.unwrap());
    part_one(reader);
    part_two(reader2);
}
