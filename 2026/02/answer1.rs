use std::collections::HashMap;
use std::env;
use std::fs;

fn solve(contents: String) -> i32 {
    let pattern = "roygbv";
    let offset: HashMap<char, i32> = pattern
        .chars()
        .enumerate()
        .map(|(index, color)| (color, index as i32))
        .collect();
 
    let program: Vec<char> = contents.chars().collect();

    let mut result: i32 = 0;
    let mut current_pos = 0;
    for i in 0..program.len() {
        let next_pos = offset.get(&program[i]).expect("Expected a number");
        println!("Current: {current_pos}, Next pos: {next_pos}, result is: {result}");

        result += next_pos - current_pos;
        if next_pos - current_pos <= 0 {
            result += 6;
        }
        current_pos = *next_pos;
    }
    println!("Current: {current_pos}, result is now: {result}");

    return result;
}

fn main() {
    let file_path = env::args().nth(1).expect("Usage: 01-1 <file_path>");
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    println!("Content\n{contents}");

    let result = solve(contents);
    println!("Result: {result:?}");
}
