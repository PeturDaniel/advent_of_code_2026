use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

fn part_one(reader: BufReader<File>) {
    let mut number_count: HashMap<u32, u32> = HashMap::new();
    for line in reader.lines() {
        let number: u32 = line.unwrap().parse().unwrap();
        number_count
            .entry(number)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut numbers = number_count.iter().collect::<Vec<_>>();
    numbers.sort_by_key(|entry| entry.1);

    let mut answer_2: u32 = 1;
    for i in 0..3 {
        answer_2 *= numbers[i].0;
    }

    let mut answer: u32 = 1;
    numbers.reverse();
    for i in 0..3 {
        answer *= numbers[i].0;
    }

    println!("{}", answer);
    println!("{}", answer_2);
}

fn main() {
    let file = File::open("input.txt");
    let reader = BufReader::new(file.unwrap());
    part_one(reader);
}
