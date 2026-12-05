use std::{
    collections::{BTreeSet, VecDeque},
    io::{self, Read, Write},
    str::FromStr,
};

fn main() {
    let mut stdout = io::BufWriter::new(io::stdout().lock());

    let mut stdin = String::new();
    io::stdin().lock().read_to_string(&mut stdin).unwrap();

    solve1(&stdin, &mut stdout);
    solve2(&stdin, &mut stdout);
}

fn solve1<W>(stdin: &str, stdout: &mut W)
where
    W: Write,
{
    let buttons = parse(stdin);

    let mut seen = BTreeSet::new();
    recurse(&mut vec![], &buttons, &mut seen);

    writeln!(stdout, "{}", seen.iter().sum::<usize>()).unwrap();
}

fn solve2<W>(stdin: &str, stdout: &mut W)
where
    W: Write,
{
    let buttons = parse(stdin);

    let mut seen: BTreeSet<usize> = BTreeSet::new();

    let mut q = VecDeque::new();
    q.push_back("0".to_string());
    seen.insert(0);

    while !q.is_empty() {
        let s = q.pop_front().unwrap();
        for &button in &buttons {
            let v = eval_one(s.clone(), button);
            if seen.insert(v.parse().unwrap()) {
                q.push_back(v);
            }
        }
    }

    writeln!(stdout, "{}", seen.iter().sum::<usize>()).unwrap();
}

fn recurse(curr: &mut Vec<Button>, buttons: &Vec<Button>, seen: &mut BTreeSet<usize>) {
    if curr.len() > 3 {
        return;
    }

    seen.insert(eval(curr));

    for &button in buttons {
        curr.push(button);
        recurse(curr, buttons, seen);
        curr.pop().unwrap();
    }
}

fn parse(stdin: &str) -> Vec<Button> {
    stdin
        .trim()
        .split_ascii_whitespace()
        .map(|s| s.parse().unwrap())
        .collect()
}

fn eval(buttons: &[Button]) -> usize {
    let mut s = "0".to_string();
    for &button in buttons {
        s = eval_one(s, button);
    }
    s.parse().unwrap()
}

fn eval_one(s: String, b: Button) -> String {
    let v: usize = s.parse().unwrap();

    let res = match b {
        Button::Value(c) => format!("{s}{c}"),
        Button::Mul(c) => {
            format!("{}", v * (c as usize))
        }
        Button::Div(c) => {
            format!("{}", v / (c as usize))
        }
        Button::Replace(v1, v2) => s.replace(v1, &v2.to_string()),
        Button::Oct => {
            format!("{v:o}")
        }
        Button::Bksp => {
            if s.len() == 1 {
                "0".to_string()
            } else {
                s[..s.len() - 1].to_string()
            }
        }
    };

    if res.len() > 4 { s } else { res }
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Value(char),
    Mul(u8),
    Div(u8),
    Replace(char, char),
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use Button::*;

        let s = s.strip_circumfix('[', ']').ok_or(())?;
        let s = s.as_bytes();

        Ok(match s {
            &[v] => Value(v as char),
            &[b'*', v] => Mul(v - b'0'),
            &[b'/', v] => Div(v - b'0'),
            &[v1, b'-', b'>', v2] => Replace(v1 as char, v2 as char),
            b"oct" => Button::Oct,
            b"bksp" => Button::Bksp,
            _ => return Err(()),
        })
    }
}
