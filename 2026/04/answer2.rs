use std::env;
use std::fs;

fn single(letters: &[char]) -> usize { 

    for n in 1..letters.len() {
        let mut pattern = vec!['?'; n];
        let mut has_mismatch = false;
        for i in 0..letters.len() {
            // println!("n: {n}, i: {i}, pattern: {pattern:?}, letters: {letters:?}");
            
            if pattern[i % n] == letters[i] || letters[i] == '?' {
                continue;
            } else if pattern[i % n] == '?' {
                pattern[i % n] = letters[i];
            } else {
                has_mismatch = true;
                // println!("Mismatch");
                break;
            }
        }
        if has_mismatch {
            continue;
        } else {
            println!("{pattern:?}");
            return n;
        }
    }
    

    return 0;
}


fn solve(contents: String) -> usize {

    let joined: String = contents.lines().collect();
    let letters: Vec<char> = joined.chars().collect();
    
    let  result = single(&letters);

    return result;
}

fn main() {
    let file_path = env::args().nth(1).expect("Usage: 01-1 <file_path>");
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    println!("Content\n{contents}");

    let result = solve(contents);
    println!("Result: {result:?}");
}


#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn samples() {
        let cases = [
            ("sample2", "?rv", 2),
            ("sample3", "o??v???y", 5),
            ("sample1", "rgbrgbrgbr", 3),
            ("sample4", "??bg?v??", 4),
            ("sample5", "??b?????", 1),
            ("sample6", "???", 1),
            ("sample7", "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r", 16),

        ];

        for (name, input, expected) in cases {
            assert_eq!(solve(input.to_owned()), expected, "{name}")
        }
    }

}