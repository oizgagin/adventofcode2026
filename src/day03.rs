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
    let grid = parse(stdin);
    let (n, m) = (grid.len(), grid[0].len());

    let mut res = 0;

    for i in 0..n {
        for j in 0..m {
            if grid[i][j] != b'#' {
                continue;
            }

            for k in 1..min(n, m) {
                if i + k < n
                    && j + k < m
                    && grid[i + k][j] == b'#'
                    && grid[i][j + k] == b'#'
                    && grid[i + k][j + k] == b'#'
                {
                    res += 1;
                }
            }
        }
    }

    writeln!(stdout, "{res}").unwrap();
}

fn solve2<W>(stdin: &str, stdout: &mut W)
where
    W: Write,
{
    let grid = parse(stdin);
    let (n, m) = (grid.len(), grid[0].len());

    let mut res = 0;

    for i in 0..n {
        for j in 0..m {
            if grid[i][j] != b'#' {
                continue;
            }

            for di in 0..min(n, m) {
                for dj in 1..min(n, m) {
                    if (i + di < n
                        && j + dj < m
                        && i + dj < n
                        && (j >= di)
                        && i + di + dj < n
                        && 0 < j + dj - di)
                        && grid[i + di][j + dj] == b'#'
                        && grid[i + dj][j - di] == b'#'
                        && grid[i + di + dj][j + dj - di] == b'#'
                    {
                        res += 1;
                    }
                }
            }
        }
    }

    writeln!(stdout, "{res}").unwrap();
}

fn parse(s: &str) -> Vec<&[u8]> {
    s.lines().map(|l| l.as_bytes()).collect()
}
