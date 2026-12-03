use std::collections::HashMap;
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
    let pattern = "roygbv";
    let offset: HashMap<char, i32> = pattern
        .chars()
        .enumerate()
        .map(|(index, color)| (color, index as i32))
        .collect();

    let program: Vec<char> = contents.chars().collect();

    let mut color_counter: HashMap<char, i32> = HashMap::new();

    for c in program {
        *color_counter.entry(c).or_insert(0) += 1;
    }
    
    for (char, count) in &color_counter {
        println!("{char:?}: {count}");
    }
    
    let mut result: i32 = 0;

    let ordered_chars: Vec<char> = "rvbgyo".chars().collect();

    let mut current_char = 'r';

    for i in 0..ordered_chars.len() {
        let next_char = &ordered_chars[i];
        
        // Can we move there?
        if !color_counter.contains_key(next_char) {
            continue;
        }
        // We could, add distance we jumped
        let current_offset = offset.get(&current_char).copied().expect("Expected offset at char");
        let next_offset = offset.get(&next_char).copied().expect("Expected offset at char");
        let dist = distance(current_offset, next_offset);
        result += dist;
        println!("Current char: {current_char}, offset: {current_offset}. Next char: {next_char}, offset: {next_offset}, dist: {dist}");

        // Now add internal jumps
        let occurences = color_counter.get(&next_char).copied().unwrap_or(0);
        result += (occurences - 1) * 6;
       
        println!("{current_char}, {result}, {occurences}");
        current_char = *next_char;
    }

    return result
    
}

fn main(){
    let file_path = env::args().nth(1).expect("Usage: 01-1 <file_path>");
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let result = solve(contents);
    println!("Result: {result:?}");
}


#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn sample1() {
        let input = "rybryb";
        let expected = 32;
        assert_eq!(solve(input.to_owned()), expected);
    }

    #[test]
    fn sample2() {
        let input = "vrvbvg";
        let expected = 33;
        assert_eq!(solve(input.to_owned()), expected);
    }

    #[test]
    fn sample3() {
        let input = "groovyyoyo";
        let expected = 55;
        assert_eq!(solve(input.to_owned()), expected);
    }

    #[test]
    fn sample4() {
        let input = "roygbvroygbvroygbv";
        let expected = 103;
        assert_eq!(solve(input.to_owned()), expected);
    }

}