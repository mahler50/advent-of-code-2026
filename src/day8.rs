use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

#[derive(Debug, Default)]
struct Input {
    seed: String,
    start: usize,
    length: usize,
}

fn parse_input(input: impl AsRef<Path>) -> io::Result<Input> {
    let mut file = File::open(input)?;
    let mut buf = String::new();
    file.read_to_string(&mut buf)?;
    let mut input = Input::default();
    if !buf.is_empty() {
        let lines: Vec<&str> = buf.split('\n').map(|s| s.trim()).collect();
        let (_, seed) = lines[0].split_once(':').unwrap();
        let (_, start) = lines[1].split_once(':').unwrap();
        let (_, length) = lines[2].split_once(':').unwrap();

        input.seed = seed.trim().to_string();
        input.start = start.trim().parse().unwrap();
        input.length = length.trim().parse().unwrap();
    }

    Ok(input)
}

fn password(input: impl AsRef<Path>) -> io::Result<String> {
    let Input {
        seed,
        start,
        length,
    } = parse_input(input)?;
    let mut sequence = Vec::with_capacity(start * 2);
    seed.chars().for_each(|c| sequence.push(c));
    let mut cnt = 1;

    while sequence.len() < start + length {
        let sub: Vec<char> = sequence
            .iter()
            .skip(cnt - 1)
            .take(cnt)
            .copied()
            .collect();
        sub.iter().rev().for_each(|c| sequence.push(*c));
        cnt += 1;
    }

    let ans = sequence.into_iter().skip(start - 1).take(length).collect();
    Ok(ans)
}

fn longer_password(input: impl AsRef<Path>) -> io::Result<String> {
    let Input {
        seed,
        start,
        length,
    } = parse_input(input)?;
    let start = start + 100000000000000;
    let ans = (0..length).map(|i| char_at(&seed, start + i)).collect();

    Ok(ans)
}

fn char_at(seed: &str, mut pos: usize) -> char {
    let m = seed.len();

    loop {
        if pos <= m {
            return seed.chars().nth(pos - 1).unwrap();
        }
        // n(n + 1) / 2 + m >= pos
        let d = pos - m;
        let mut n = ((1 + 8 * d).isqrt() - 1) / 2;
        if n * (n + 1) / 2 < d {
            n += 1;
        }

        let prev_len = m + (n - 1) * n / 2;
        let q = pos - prev_len;
        pos = 2 * n - q;
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::day8::{longer_password, password};

    #[test]
    fn test() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input/input8.txt");
        let ans = password(path).unwrap();
        println!("{}", ans);
    }

    #[test]
    fn test2() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input/input8.txt");
        let ans = longer_password(path).unwrap();
        println!("{}", ans);
    }
}
