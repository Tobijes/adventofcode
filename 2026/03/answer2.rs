use std::collections::HashSet;
use std::collections::HashMap;
use std::env;
use std::fs;

type Point = (i64, i64);
type Rect = (Point, Point, Point, Point);


fn squared_distance(p1:Point, p2:Point) -> i64 {
    let dx = p1.0.abs_diff(p2.0) as i64;
    let dy = p1.1.abs_diff(p2.1) as i64;
    return dx * dx + dy * dy;
}



fn solve(contents: String) -> i32 {
    let grid: Vec<Vec<char>> = contents.split("\n").map(|s| s.chars().collect()).collect();
    // println!("{:#?}", grid);
    let dim: usize = grid.len();
    let mut points: Vec<Point> = Vec::new();
    let mut points_set: HashSet<Point> = HashSet::new(); 
    let mut rects: HashSet<Rect> = HashSet::new();
    for r in 0..dim {
        for c in 0..dim {
            if grid[r][c] == '#' {
                let p: (i64, i64) = (c as i64, r as i64);
                points.push(p);
                points_set.insert(p);
            }  
        }
    }

    for p in &points {
        println!("{p:?}");
    }


    for i in 0..points.len() {
        for j in (i + 1)..points.len(){ 
            let p1 = points[i];
            let p2 = points[j];
            let dx = p1.0 - p2.0;
            let dy = p1.1 - p2.1;
            let vd = (dx, dy);
            let vd_rc = (vd.1, -vd.0);
            let vd_rcc = (-vd.1, vd.0);
            
            for (x, y) in [vd_rc, vd_rcc] {
                let p1_v = (p1.0 + x, p1.1 + y);
                let p2_v = (p2.0 + x, p2.1 + y);
    
                if !points_set.contains(&p1_v) || !points_set.contains(&p2_v) {
                    continue;
                }

                let diag1 = squared_distance(p1, p2_v);
                let diag2 = squared_distance(p1_v, p2);

                if diag1 != diag2 {
                    continue;
                }

                let mut corners = [p1, p2, p1_v, p2_v];
                corners.sort_unstable();
                let [a,b,c,d] = corners;

                let rect = (a,b,c,d);
                println!("{rect:?}");
                rects.insert(rect);

            }
        }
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
".#...
....#
.....
#....
...#.", 1),

("sample3", 
"..#..
.....
#...#
.....
..#..", 1),

("sample4", 
"....#..
.......
#......
.......
......#
.......
..#....", 1),

("sample5", 
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#", 6),

("sample6", 
"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..", 6),

("sample7", 
"#.###
.##.#
##.##
.#.#.
.##.#", 5),

("sample8", 
"#######
#######
#######
#######
#######
#######
#######", 196)

];

        for (name, input, expected) in cases {
            assert_eq!(solve(input.to_owned()), expected, "{name}")
        }
    }

}