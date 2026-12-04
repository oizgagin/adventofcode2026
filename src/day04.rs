use std::{
    cmp::min,
    io::{self, Read, Write},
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
    let barcodes = parse(stdin);

    let mut res = 0;
    for pat in barcodes {
        let mut pat = pat.to_owned();
        res += bruteforce(&mut pat, 0);
    }

    writeln!(stdout, "{res}").unwrap();
}

fn solve2<W>(stdin: &str, stdout: &mut W)
where
    W: Write,
{
    let barcodes = parse(stdin);
    let barcode = barcodes.concat();

    for i in 1..barcode.len() {
        let mut prefix = barcode[..i].to_owned();
        if bruteforce2(&mut prefix, 0, &barcode) {
            writeln!(stdout, "{i}").unwrap();
            return;
        }
    }
}

const COLORS: &str = "roygbv";

fn parse(s: &str) -> Vec<&[u8]> {
    s.lines().map(|l| l.as_bytes()).collect()
}

fn okay(p: &[u8], full: &[u8]) -> bool {
    for i in 0..full.len() {
        assert!(p[i % p.len()] != b'?');
        if !matches(p[i % p.len()], full[i]) {
            return false;
        }
    }
    true
}

fn matches(b: u8, f: u8) -> bool {
    f == b'?' || b == f
}

fn can_place(b: u8, mut i: usize, n: usize, full: &[u8]) -> bool {
    while i < full.len() {
        if !matches(b, full[i]) {
            return false;
        }
        i += n;
    }
    true
}

fn bruteforce2(p: &mut [u8], i: usize, full: &[u8]) -> bool {
    if i == p.len() {
        return okay(p, full);
    }

    if p[i] != b'?' {
        if !can_place(p[i], i, p.len(), full) {
            return false;
        }
        return bruteforce2(p, i + 1, full);
    }

    for c in COLORS.bytes() {
        p[i] = c;

        if !can_place(p[i], i, p.len(), full) {
            continue;
        }

        if bruteforce2(p, i + 1, full) {
            return true;
        }

        p[i] = b'?';
    }

    false
}

fn bruteforce(p: &mut [u8], i: usize) -> usize {
    if i == p.len() {
        return instructions(p);
    }

    if p[i] != b'?' {
        return bruteforce(p, i + 1);
    }

    let mut res = p.len();
    for c in COLORS.bytes() {
        p[i] = c;
        res = min(res, bruteforce(p, i + 1));
        p[i] = b'?';
    }

    res
}

fn instructions(p: &[u8]) -> usize {
    for i in 1..=p.len() {
        if p[..i].iter().cycle().take(p.len()).eq(p) {
            return i;
        }
    }
    usize::MAX
}
