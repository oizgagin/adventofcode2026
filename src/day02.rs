use std::io::{self, Read, Write};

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
    let program = parse(stdin);

    let mut res = 0;

    let mut p1 = b'r';
    for &p2 in program {
        res += dist(p1, p2);
        p1 = p2;
    }

    writeln!(stdout, "{res}").unwrap();
}

fn solve2<W>(stdin: &str, stdout: &mut W)
where
    W: Write,
{
    let program = parse(stdin);

    let mut c = vec![0; PATTERN.len()];
    for &b in program {
        c[index(b)] += 1;
    }

    let mut res = 0;

    let mut p1 = b'r';
    for _ in 0..program.len() {
        let p2 = PATTERN
            .bytes()
            .max_by_key(|&b| {
                if c[index(b)] == 0 {
                    isize::MIN
                } else {
                    dist(p1, b).cast_signed()
                }
            })
            .unwrap();

        c[index(p2)] -= 1;
        res += dist(p1, p2);

        p1 = p2;
    }

    writeln!(stdout, "{res}").unwrap();
}

const PATTERN: &str = "roygbv";

fn index(b: u8) -> usize {
    PATTERN.find(b as char).unwrap()
}

fn dist(from: u8, to: u8) -> usize {
    let (i, j) = (index(from), index(to));
    if i < j { j - i } else { j + 6 - i }
}

fn parse(s: &str) -> &[u8] {
    s.trim().as_bytes()
}
