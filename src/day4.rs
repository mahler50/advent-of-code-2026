use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

fn fewest_instructions(input: &str) -> io::Result<usize> {
    let mut ans = 0;
    let file = File::open(input)?;
    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line?;
        ans += min_instructions(&line);
    }

    Ok(ans)
}

fn giant_fewest_instructions(input: &str) -> io::Result<usize> {
    let file = File::open(input)?;
    let reader = BufReader::new(file);
    let giant_barcode: String = reader
        .lines()
        .map(|line| line.unwrap_or("".to_string()))
        .collect();
    let ans = min_instructions(&giant_barcode);

    Ok(ans)
}

fn min_instructions(s: &str) -> usize {
    if s.is_empty() {
        return 0;
    }

    for p in 1..s.len() + 1 {
        let mut color = vec![' '; p];
        let mut ok = true;

        for (i, ch) in s.char_indices() {
            if ch == '?' {
                continue;
            }
            let r = i % p;
            if color[r] == ' ' {
                color[r] = ch;
            } else if color[r] != ch {
                ok = false;
                break;
            }
        }

        if ok {
            return p;
        }
    }

    s.len()
}

#[cfg(test)]
mod tests {
    use crate::day4::{fewest_instructions, giant_fewest_instructions};

    #[test]
    fn test() {
        let ans =
            fewest_instructions("input\\input4.txt").unwrap();
        println!("{}", ans);
    }

    #[test]
    fn test2() {
        let ans =
            giant_fewest_instructions("input\\input4.txt")
                .unwrap();
        println!("{}", ans);
    }
}
