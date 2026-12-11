use std::{
    collections::{HashSet, VecDeque},
    fmt::Display,
    fs::File,
    io::{self, BufRead, BufReader},
    str::FromStr,
};

use crate::day5::Button::{BakSpace, Divide, Empty, Mulitiply, Number, ToOct, Transfer};

fn every_possible_compose(input: &str) -> io::Result<usize> {
    let file = File::open(input)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line)?;

    let buttons: Vec<&str> = line.split(' ').map(|s| s.trim()).collect();
    let mut buttons: Vec<Button> = buttons
        .into_iter()
        .map(|b| Button::from_str(b).unwrap())
        .collect();
    buttons.push(Button::Empty);

    let mut set = HashSet::new();
    for a in buttons.iter() {
        for b in buttons.iter() {
            for c in buttons.iter() {
                let init = Button::Number(0);
                if let Number(num) = init.apply(a).apply(b).apply(c) {
                    set.insert(num);
                }
            }
        }
    }

    Ok(set.into_iter().sum())
}

fn every_possible_compose2(input: &str) -> io::Result<usize> {
    let file = File::open(input)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    reader.read_line(&mut line)?;

    let buttons: Vec<&str> = line.split(' ').map(|s| s.trim()).collect();
    let buttons: Vec<Button> = buttons
        .into_iter()
        .map(|b| Button::from_str(b).unwrap())
        .collect();

    let mut visited = [false; 10000];
    visited[0] = true;
    let mut queue = VecDeque::new();
    queue.push_back(Button::Number(0));

    while !queue.is_empty() {
        let x = queue.pop_front().unwrap();
        for b in buttons.iter() {
            let y = x.apply(b);
            if let Number(y) = y {
                if y > 9999 {
                    continue;
                }

                if !visited[y] {
                    visited[y] = true;
                    queue.push_back(Number(y));
                }
            }
        }
    }

    let ans = visited
        .into_iter()
        .enumerate()
        .filter(|(_, b)| *b)
        .map(|(i, _)| i)
        .sum();

    Ok(ans)
}

#[derive(Debug, Eq, Clone, Copy)]
enum Button {
    Number(usize),
    Mulitiply(usize),
    Divide(usize),
    Transfer(u8, u8),
    ToOct,
    BakSpace,
    Empty,
}

impl Button {
    fn apply(self, other: &Self) -> Self {
        if let Number(mut cur) = self {
            match other {
                Number(num) => {
                    if cur == 0 {
                        Number(*num)
                    } else {
                        let mut num_str = cur.to_string();
                        num_str.push_str(&num.to_string());
                        Number(num_str.parse::<usize>().unwrap())
                    }
                }
                Mulitiply(num) => {
                    cur *= *num;
                    Number(cur)
                }
                Divide(num) => {
                    cur /= *num;
                    Number(cur)
                }
                Transfer(from, to) => {
                    let num_bytes: Vec<u8> = cur
                        .to_string()
                        .as_bytes()
                        .iter()
                        .map(|x| if *x == *from { *to } else { *x })
                        .collect();
                    Number(
                        String::from_utf8(num_bytes)
                            .unwrap()
                            .parse::<usize>()
                            .unwrap(),
                    )
                }
                ToOct => {
                    if cur == 0 {
                        return Number(0);
                    }
                    let mut strs = vec![];
                    while cur > 0 {
                        let n = cur % 8;
                        cur /= 8;
                        strs.push(n.to_string());
                    }
                    let oct_str: String = strs.into_iter().rev().collect();

                    Number(oct_str.parse::<usize>().unwrap())
                }
                BakSpace => {
                    let mut num_str = cur.to_string();
                    if num_str.len() == 1 {
                        Number(0)
                    } else {
                        num_str.pop();
                        Number(num_str.parse::<usize>().unwrap())
                    }
                }
                Empty => Number(cur),
            }
        } else {
            eprintln!("can only apply on number, but has: {}", self);
            self
        }
    }
}

impl FromStr for Button {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();
        match bytes.len() {
            3 => Ok(Button::Number((bytes[1] - b'0') as usize)),
            4 => match bytes[1] {
                b'*' => Ok(Button::Mulitiply((bytes[2] - b'0') as usize)),
                b'/' => Ok(Button::Divide((bytes[2] - b'0') as usize)),
                _ => unreachable!("invalid button: {}", s),
            },
            5 => Ok(Button::ToOct),
            6 => {
                if bytes[1] == b'b' {
                    Ok(Button::BakSpace)
                } else if bytes[2] == b'-' && bytes[3] == b'>' {
                    Ok(Button::Transfer(bytes[1], bytes[4]))
                } else {
                    unreachable!("invalid button: {}", s)
                }
            }
            _ => unreachable!("invalid button: {}", s),
        }
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Number(num) => write!(f, "{}", num),
            Self::Mulitiply(num) => write!(f, "*{}", num),
            Self::Divide(num) => write!(f, "/{}", num),
            Self::Transfer(from, to) => write!(f, "{}->{}", from, to),
            Self::ToOct => write!(f, "oct"),
            Self::BakSpace => write!(f, "bksp"),
            Self::Empty => write!(f, "empty"),
        }
    }
}

impl PartialEq for Button {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Number(this), Number(that)) => this.eq(that),
            (Mulitiply(this), Mulitiply(that)) => this.eq(that),
            (Divide(this), Divide(that)) => this.eq(that),
            (Transfer(this_from, this_to), Transfer(that_from, that_to)) => {
                this_from.eq(that_from) && this_to.eq(that_to)
            }
            (ToOct, ToOct) | (BakSpace, BakSpace) | (Empty, Empty) => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use crate::day5::{
        Button::{self, Number},
        every_possible_compose, every_possible_compose2,
    };

    #[test]
    fn test() {
        let ans = every_possible_compose("input\\input5.txt")
            .unwrap();
        println!("{}", ans);
    }

    #[test]
    fn test2() {
        let ans = every_possible_compose2("input\\input5.txt")
            .unwrap();
        println!("{}", ans);
    }

    #[test]
    fn test_button_apply() {
        let mut init = Button::Number(0);
        init = init.apply(&Button::Number(9));
        assert_eq!(Number(9), init);
        init = init.apply(&Button::ToOct);
        assert_eq!(Number(11), init);
        init = init.apply(&Button::BakSpace);
        assert_eq!(Number(1), init);

        init = Button::Number(0);
        init = init
            .apply(&Button::Number(9))
            .apply(&Button::ToOct)
            .apply(&Button::Number(9));
        assert_eq!(Number(119), init);

        init = Button::Number(0);
        init = init
            .apply(&Button::Number(9))
            .apply(&Button::Mulitiply(9))
            .apply(&Button::Transfer(b'1', b'9'));
        assert_eq!(Number(89), init);
    }

    #[test]
    fn test_transfer() {
        let input = "[1->9]";
        let button = Button::from_str(input).unwrap();
        assert_eq!(Button::Transfer(b'1', b'9'), button);
        let mut init = Button::Number(81);
        init = init.apply(&button);
        assert_eq!(Button::Number(89), init);
    }
}
