use std::env;
use std::fs;

type Point = (usize, usize);
type Rect = (Point, Point);

fn solve(contents: String) -> i32 {
    let grid: Vec<Vec<char>> = contents.split("\n").map(|s| s.chars().collect()).collect();
    // println!("{:#?}", grid);
    let dim = grid.len();

    let mut rects: Vec<Rect> = Vec::new();
    for r in 0..dim {
        for c in 0..dim {
            if grid[r][c] != '#' {
                continue;
            }
            // First scan vertically
            for sr in r+1..dim {
                if grid[sr][c] != '#' {
                    continue;
                }
                let h = sr - r;
                if c+h >= dim {
                    continue;
                }
                if grid[r][c+h] == '#' && grid[sr][c+h] == '#' {
                    let r: Rect = ((r,c), (sr,c+h));
                    rects.push(r);                
                }
                
            }
        }
    }

    for r in &rects {
        println!("{r:?}");
    }
    let result = rects.len() as i32;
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
("sample1", 
"#...#
.....
.....
.....
#...#", 1),

("sample2", 
".#..#
.....
.....
.#..#
.....", 1),

("sample3", 
".....
.....
.##..
.##..
.....", 1),

("sample4", 
"#.###
.##.#
##.##
.#.#.
.##.#", 1),

("sample5", 
"#..#
.##.
.##.
#..#", 2),

("sample6", 
"#...#
.....
..#.#
.....
#.#.#", 2),

("sample7", 
"#...#..
.......
..#...#
.......
#...#..
.......
..#...#", 2),

("sample8", 
".##..
.##.#
.....
#.##.
..##.", 2),

("sample9", 
"#.#.#
.....
#.#.#
.....
#.#.#", 5),

("sample10", 
"#####
#####
#####
#####
#####", 30),




];

        for (name, input, expected) in cases {
            assert_eq!(solve(input.to_owned()), expected, "{name}")
        }
    }

}