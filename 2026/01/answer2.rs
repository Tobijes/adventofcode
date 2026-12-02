use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let file_path = env::args().nth(1).expect("Usage: 01-1 <file_path>");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    println!("Content\n{contents}");

    let numbers: Vec<i32> = contents
        .split_whitespace()
        .map(|s| s.parse::<i32>().expect("Expected an integer"))
        .collect();

    println!("{numbers:?}");

    let mut numbers_counter = HashMap::new();

    for n in numbers {
        let entry = numbers_counter.entry(n).or_insert(0);
        *entry += 1;
    }

    for (number, count) in &numbers_counter {
        println!("{number:?}: {count}");
    }

    let mut entries: Vec<_> = numbers_counter.iter().collect();
    entries.sort_by(|a, b| a.1.cmp(b.1));

    let result: i32 = entries
        .iter()
        .take(3)
        .map(|&(number, _count) | *number)
        .product();

    println!("Result: {result:?}");
}
