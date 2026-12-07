use std::{
    collections::HashSet,
    fs::File,
    io::{self, BufRead, BufReader},
};

fn squares(input: &str) -> io::Result<usize> {
    let file = File::open(input)?;
    let reader = BufReader::new(file);
    let mut trees = vec![];
    let mut tree_set = HashSet::new();
    let mut ans = 0;

    for (i, line) in reader.lines().enumerate() {
        let line = line?;
        for (j, &x) in line.as_bytes().iter().enumerate() {
            if x == b'#' {
                trees.push((i, j));
                tree_set.insert((i, j));
            }
        }
    }

    for (i, left_top) in trees.iter().enumerate() {
        let (x1, y1) = (left_top.0, left_top.1);
        for j in i + 1..trees.len() {
            let right_bottom = trees[j];
            let (x2, y2) = (right_bottom.0, right_bottom.1);
            if x1 >= x2 || y1 >= y2 || x2 - x1 != y2 - y1 {
                continue;
            }

            if tree_set.contains(&(x1, y2)) && tree_set.contains(&(x2, y1)) {
                ans += 1;
            }
        }
    }

    Ok(ans)
}

fn rotated_squares(input: &str) -> io::Result<usize> {
    let file = File::open(input)?;
    let reader = BufReader::new(file);
    let mut trees = vec![];
    let mut tree_set = HashSet::new();
    let mut ans = 0;

    for (i, line) in reader.lines().enumerate() {
        let line = line?;
        for (j, &x) in line.as_bytes().iter().enumerate() {
            if x == b'#' {
                trees.push((i as i64, j as i64));
                tree_set.insert((i as i64, j as i64));
            }
        }
    }

    for (i, left_top) in trees.iter().enumerate() {
        let (x1, y1) = (left_top.0, left_top.1);
        for j in i + 1..trees.len() {
            let right_bottom = trees[j];
            let (x2, y2) = (right_bottom.0, right_bottom.1);
            // 坐标非整数
            if x1 > x2 || y1 > y2 {
                continue;
            }

            if x1 != x2
                && y1 != y2
                && x2 - x1 == y2 - y1
                && tree_set.contains(&(x1, y2))
                && tree_set.contains(&(x2, y1))
            {
                ans += 1;
                continue;
            }

            if (x1 + x2 + y1 + y2) % 2 != 0 {
                continue;
            }

            let (dx, dy) = (x2 - x1, y2 - y1);
            let (x3, y3) = ((x1 + x2 - dy) / 2, (y1 + y2 + dx) / 2);
            let (x4, y4) = ((x1 + x2 + dy) / 2, (y1 + y2 - dx) / 2);

            if x2 > x1 && tree_set.contains(&(x3, y3)) && tree_set.contains(&(x4, y4)) {
                ans += 1
            }
        }
    }

    Ok(ans)
}

#[cfg(test)]
mod tests {
    use crate::day3::{rotated_squares, squares};

    #[test]
    fn test() {
        let ans = squares("input\\input3.txt").unwrap();
        println!("{}", ans);
    }

    #[test]
    fn test2() {
        let rotated_ans =
            rotated_squares("input\\input3.txt").unwrap();
        println!("{}", rotated_ans);
    }
}
