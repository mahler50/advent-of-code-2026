use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufRead, BufReader},
};

fn multiply_three_ids(input: &str, asc: bool) -> io::Result<usize> {
    let file = File::open(input)?;
    let reader = BufReader::new(file);
    let mut cnt = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let id = line.parse::<usize>().unwrap();
        *cnt.entry(id).or_insert(0) += 1;
    }

    let mut ids: Vec<(usize, i32)> = cnt.into_iter().collect();
    ids.sort_by_key(|pair| if asc { pair.1 } else { -pair.1 });
    let ans = ids.iter().take(3).map(|pair| pair.0).product();

    Ok(ans)
}

#[cfg(test)]
mod tests {
    use crate::day1::multiply_three_ids;

    #[test]
    fn test() {
        let ans = multiply_three_ids(
            "D:\\Programming\\personal\\aoc2026\\input\\input1.txt",
            false,
        )
        .unwrap();
        println!("{}", ans);
    }

    #[test]
    fn test2() {
        let ans = multiply_three_ids(
            "D:\\Programming\\personal\\aoc2026\\input\\input1.txt",
            true,
        )
        .unwrap();
        println!("{}", ans);
    }
}
