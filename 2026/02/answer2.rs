use std::env;
use std::fs;

fn distance(from: i32, to: i32) -> i32 {
    if to - from <= 0 {
        return 6 + to - from;
    } else {
        return to - from;
    }
}

fn solve(contents: String) -> i32 {
    let program: Vec<char> = contents.chars().collect();

    let result: i32 = 0;

    return result
    
}

fn main(){
    let file_path = env::args().nth(1).expect("Usage: 01-1 <file_path>");
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let result = solve(contents);
    println!("Result: {result:?}");
}