use std::collections::HashSet;
use std::collections::VecDeque;
use std::env;
use std::fs;

fn check(pattern: &[char], target: &[char]) -> bool{
    let pattern_len = pattern.len();
    let target_len = target.len();

    for i in 0..target_len {
        if pattern[i % pattern_len] != target[i] && target[i] != '?' {
            return false;
        }
    }

    return true;
}

fn single(letters: &[char]) -> usize { 

    let unique_letters: HashSet<char> = letters.iter().filter(|l| **l != '?').copied().collect();
    if unique_letters.len() == 0 {
        // Easy case, all '?'
        return 1;
    }

    let mut queue: VecDeque<Vec<char>> = VecDeque::new();
    if letters[0] == '?' {
        for &l in &unique_letters {
            queue.push_back(vec![l]);
        }
    } else {
        queue.push_back(vec![letters[0]]);
    }

    let mut paths: Vec<Vec<char>> = Vec::new();
    while let Some(mut path) = queue.pop_front() {
        // Basis criteria, end when we are thru string
        if path.len() == letters.len() {
            paths.push(path);
            continue;
        }
        if check(&path, &letters) {
            paths.push(path);
            continue;
        }

        let next_letter = letters[path.len()];
        if next_letter == '?' {
            for &l in &unique_letters {
                let mut branch = path.clone();
                branch.push(l);
                queue.push_back(branch);
            }
        } else {
            path.push(next_letter);
            queue.push_back(path);
        }



    }
    println!("Paths: {paths:?}");

    return paths.iter().map(|path|path.len()).min().unwrap();
}

// fn single(letters: &[char]) -> usize {

//     let unique_letters: HashSet<char> = letters.iter().filter(|l| **l != '?').copied().collect();
//     for n in 1..=letters.len() {

//         let ngrams: HashSet<Vec<char>> = HashSet::new();

        

//         for i in 0..(letters.len()-n) {
//             f
//         }


//         let ngrams = ngrams(&letters, n);

        
//         for ngram in ngrams {
//             if check(ngram, letters) {
//                 return n;
//             }
//         }
//     }

//     return 0;
// }

fn solve(contents: String) -> usize {

    let grid: Vec<Vec<char>> = contents.split("\n").map(|s| s.chars().collect()).collect();
    
    let mut result = 0;

    for line in grid {
        result += single(&line);
    }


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
            ("sample1", "rgbrgbrgbr", 3),
            ("sample2", "?rv", 2),
            ("sample3", "o??v???y", 5),
            ("sample4", "??bg?v??", 4),
            ("sample5", "??b?????", 1),
            ("sample6", "???", 1),

        ];

        for (name, input, expected) in cases {
            assert_eq!(solve(input.to_owned()), expected, "{name}")
        }
    }

}