use std::{
    collections::BTreeMap,
    io::{self, Read, Write},
};

fn main() {
    let mut stdout = io::BufWriter::new(io::stdout().lock());

    let mut stdin = String::new();
    io::stdin().lock().read_to_string(&mut stdin).unwrap();

    solve(&stdin, &mut stdout);
}

fn solve<W>(stdin: &str, stdout: &mut W)
where
    W: Write,
{
    let mut nums = parse(stdin);
    nums.sort_unstable();

    let c = BTreeMap::from_iter(nums.chunk_by(|a, b| a == b).map(|c| (c[0], c.len())));

    nums.dedup();
    nums.sort_by_key(|k| c[k]);

    let res1: usize = nums.iter().rev().take(3).product();
    writeln!(stdout, "{res1}").unwrap();

    let res2: usize = nums.iter().take(3).product();
    writeln!(stdout, "{res2}").unwrap();
}

fn parse(s: &str) -> Vec<usize> {
    s.lines().filter_map(|l| l.parse().ok()).collect()
}
