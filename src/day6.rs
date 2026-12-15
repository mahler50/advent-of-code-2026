use std::{
    collections::{HashMap, VecDeque},
    fs::File,
    io::{self, BufRead, BufReader},
};

type TransformFn = Box<dyn Fn((i32, i32)) -> (i32, i32)>;

fn liner_transforms() -> [(&'static str, TransformFn); 8] {
    [
        ("identity", Box::new(|(x, y)| (x, y))),
        ("rot90ccw", Box::new(|(x, y)| (-y, x))),
        ("rot180", Box::new(|(x, y)| (-x, -y))),
        ("rot90cw", Box::new(|(x, y)| (y, -x))),
        ("filpH", Box::new(|(x, y)| (-x, y))),
        ("flipV", Box::new(|(x, y)| (x, -y))),
        ("transpose", Box::new(|(x, y)| (y, x))),
        ("antitranspose", Box::new(|(x, y)| (-y, -x))),
    ]
}

fn middle_of_grid(input: &str) -> io::Result<i32> {
    let file = File::open(input)?;
    let reader = BufReader::new(file);
    let graph = build_graph(reader)?;
    let corners: Vec<i32> = graph
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    let a = corners[0];
    let dist_a = bfs(a, &graph);

    let b = corners
        .iter()
        .max_by_key(|x| dist_a.get(*x).unwrap_or(&0))
        .unwrap();
    let d = dist_a.get(b).unwrap();

    let c = corners.iter().find(|x| **x != a && **x != *b).unwrap();
    let l = dist_a.get(c).unwrap();
    let dist_c = bfs(*c, &graph);

    let u_mid = l / 2;
    let w_mid = (d - l) / 2;

    let mut ans = 0;
    for k in graph.keys() {
        let u = (dist_a.get(k).unwrap() + dist_c.get(k).unwrap() - l) / 2;
        let w = dist_a.get(k).unwrap() - u;
        if (u, w) == (u_mid, w_mid) {
            ans = *k;
            break;
        }
    }

    Ok(ans)
}

fn coordinates_of_2026(input: &str) -> io::Result<(i32, i32)> {
    let file = File::open(input)?;
    let reader = BufReader::new(file);
    let graph = build_graph(reader)?;
    let coords = reconstruct_coords(&graph);
    let anchors = [(1, 47, 30), (2, 29, 59), (3, 56, 35)];
    let (_name, t, dx, dy) = find_orientation(&coords, &anchors).unwrap();

    let (x, y) = t(*coords.get(&2026).unwrap());

    Ok((x + dx, y + dy))
}

fn reconstruct_coords(graph: &HashMap<i32, Vec<i32>>) -> HashMap<i32, (i32, i32)> {
    let corners: Vec<i32> = graph
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    let a = corners[0];
    let dist_a = bfs(a, graph);

    let b = corners
        .iter()
        .max_by_key(|x| dist_a.get(*x).unwrap_or(&0))
        .unwrap();

    let c = corners.iter().find(|x| **x != a && **x != *b).unwrap();
    let l = dist_a.get(c).unwrap();
    let dist_c = bfs(*c, graph);

    let mut coords = HashMap::new();
    for k in graph.keys() {
        let w = (dist_a.get(k).unwrap() + dist_c.get(k).unwrap() - l) / 2;
        let u = dist_a.get(k).unwrap() - w;
        coords.insert(*k, (w, u));
    }

    coords
}

fn find_orientation(
    coords: &HashMap<i32, (i32, i32)>,
    anchors: &[(i32, i32, i32); 3],
) -> Option<(&'static str, TransformFn, i32, i32)> {
    for (name, t) in liner_transforms() {
        let (id1, tx1, ty1) = anchors[0];
        let (x1, y1) = t(*coords.get(&id1).unwrap());
        let dx = tx1 - x1;
        let dy = ty1 - y1;
        let mut ok = true;

        for (light_id, tx, ty) in anchors {
            let (x, y) = t(*coords.get(light_id).unwrap());
            if (x + dx, y + dy) != (*tx, *ty) {
                ok = false;
                break;
            }
        }
        if ok {
            return Some((name, t, dx, dy));
        }
    }
    None
}

fn build_graph(reader: BufReader<File>) -> io::Result<HashMap<i32, Vec<i32>>> {
    let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        let (left, right) = line.split_once('-').unwrap();
        let left = left.parse::<i32>().unwrap();
        for r in right.split(',') {
            let r = r.parse::<i32>().unwrap();
            (*graph.entry(left).or_insert(vec![])).push(r);
            (*graph.entry(r).or_insert(vec![])).push(left);
        }
    }

    Ok(graph)
}

fn bfs(start: i32, graph: &HashMap<i32, Vec<i32>>) -> HashMap<i32, i32> {
    let mut dist = HashMap::new();
    dist.insert(start, 0);
    let mut queue = VecDeque::new();
    queue.push_back(start);
    while !queue.is_empty() {
        let u = queue.pop_front().unwrap();
        for v in graph.get(&u).unwrap_or(&Vec::new()) {
            if !dist.contains_key(v) {
                dist.insert(*v, *dist.get(&u).unwrap_or(&0) + 1);
                queue.push_back(*v);
            }
        }
    }

    dist
}

#[cfg(test)]
mod tests {
    use crate::day6::{coordinates_of_2026, middle_of_grid};

    #[test]
    fn test() {
        let ans = middle_of_grid("input\\input6.txt").unwrap();
        println!("{}", ans);
    }

    #[test]
    fn test2() {
        let ans = coordinates_of_2026("input\\input6.txt").unwrap();
        println!("({}, {})", ans.0, ans.1);
    }
}
