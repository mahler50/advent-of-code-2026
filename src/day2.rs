use std::{
    collections::HashMap,
    fs::File,
    io::{self, BufReader, Read},
    sync::LazyLock,
};

const WAY_POINTS: &[u8] = "roygbv".as_bytes();

static DIST_MAP: LazyLock<HashMap<(u8, u8), usize>> = LazyLock::new(|| {
    let mut map = HashMap::with_capacity(WAY_POINTS.len() * WAY_POINTS.len());
    for (i, &first) in WAY_POINTS.iter().enumerate() {
        for j in 1..=WAY_POINTS.len() {
            let second = WAY_POINTS[(i + j) % WAY_POINTS.len()];
            map.insert((first, second), j);
        }
    }

    map
});

fn waypoint_distance(input: &str) -> io::Result<usize> {
    let file = File::open(input)?;
    let mut reader = BufReader::new(file);
    let mut buf = vec![];
    reader.read_to_end(&mut buf)?;
    let mut current = b'r';
    let mut ans = 0;

    for t in buf {
        ans += *DIST_MAP.get(&(current, t)).unwrap_or(&0);
        current = t;
    }

    // for ((a, b), v) in DIST_MAP.iter() {
    //     println!("dist between {} and {} is {}", *a as char, *b as char, v);
    // }

    Ok(ans)
}

fn reranged_waypoint_distance(input: &str) -> io::Result<usize> {
    let mut ans = 0;
    let file = File::open(input)?;
    let mut reader = BufReader::new(file);
    let mut buf = vec![];
    reader.read_to_end(&mut buf)?;
    let mut cnt = HashMap::new();
    for b in buf {
        *cnt.entry(b).or_insert(0) += 1;
    }

    let mut current = b'r';
    if cnt.contains_key(&current) {
        ans += cnt.get(&current).unwrap() * 6;
    }

    for &t in WAY_POINTS[1..].iter().rev() {
        if cnt.contains_key(&t) {
            ans += DIST_MAP.get(&(current, t)).unwrap() + (cnt.get(&t).unwrap() - 1) * 6;
            current = t;
        }
    }
    Ok(ans)
}

#[cfg(test)]
mod tests {
    use crate::day2::{reranged_waypoint_distance, waypoint_distance};

    #[test]
    fn test() {
        let ans1 =
            waypoint_distance("input\\input2.txt").unwrap();
        println!("{}", ans1);
    }

    #[test]
    fn test2() {
        let ans2 =
            reranged_waypoint_distance("input\\input2.txt")
                .unwrap();
        println!("{}", ans2);
    }
}
