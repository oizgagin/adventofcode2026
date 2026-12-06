use std::{
    collections::{BTreeMap, HashSet, VecDeque},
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
    let g = parse(stdin);
    writeln!(stdout, "{}", center(&g)).unwrap();
}

fn solve2<W>(stdin: &str, stdout: &mut W)
where
    W: Write,
{
    let g = parse(stdin);

    let corners: Vec<_> = g.keys().filter(|&&n| g[&n].len() == 2).copied().collect();

    for corner in corners {
        let neighs = &g[&corner];
        let (n1, n2) = (neighs[0], neighs[1]);

        {
            let mut p = new_p();
            set_c(&mut p, (0, 0), corner);
            set_c(&mut p, (0, 1), n1);
            set_c(&mut p, (1, 0), n2);

            fill_p(&mut p, &g);
            if let Some((x, y)) = check_p(&p) {
                writeln!(stdout, "{x},{y}").unwrap();
                return;
            }
        }

        {
            let mut p = new_p();
            set_c(&mut p, (0, 0), corner);
            set_c(&mut p, (0, 1), n2);
            set_c(&mut p, (1, 0), n1);

            fill_p(&mut p, &g);
            if let Some((x, y)) = check_p(&p) {
                writeln!(stdout, "{x},{y}").unwrap();
                return;
            }
        }
    }

    unreachable!()
}

type C = (isize, isize);

type Plane = (BTreeMap<C, usize>, BTreeMap<usize, C>);

fn new_p() -> Plane {
    (BTreeMap::new(), BTreeMap::new())
}

fn check_p(p: &Plane) -> Option<C> {
    let exp1 = (47, 30);
    let exp2 = (29, 59);
    let exp3 = (56, 35);

    let c1 = get_n(p, 1);
    let d = (exp1.0 - c1.0, exp1.1 - c1.1);

    if add_c(get_n(p, 2), d) == exp2 && add_c(get_n(p, 3), d) == exp3 {
        return Some(add_c(get_n(p, 2026), d));
    }

    None
}

fn fill_p(p: &mut Plane, g: &G) {
    let n = g.len().isqrt();

    for diag in 2..(n as isize) {
        let d = (1, -1);

        let mut curr = (0, diag);
        while add_c(curr, d) != (diag, 0) {
            curr = add_c(curr, d);

            let n1 = get_c(p, add_c(curr, (-1, 0)));
            let n2 = get_c(p, add_c(curr, (0, -1)));

            let candidates = common_neighs(p, g, n1, n2);
            assert_eq!(candidates.len(), 1, "{n1} & {n2}");

            set_c(p, curr, candidates[0]);
        }

        let n1 = get_c(p, (0, diag - 1));
        for &v in &g[&n1] {
            if !has_n(p, v) {
                set_c(p, (0, diag), v);
                break;
            }
        }

        let n2 = get_c(p, (diag - 1, 0));
        for &v in &g[&n2] {
            if !has_n(p, v) {
                set_c(p, (diag, 0), v);
                break;
            }
        }
    }

    for x in 1..(n as isize) {
        let d = (1, -1);

        let mut curr = (x, (n - 1) as isize);
        while curr.0 < n as isize {
            let n1 = get_c(p, add_c(curr, (-1, 0)));
            let n2 = get_c(p, add_c(curr, (0, -1)));

            let candidates = common_neighs(p, g, n1, n2);
            assert_eq!(candidates.len(), 1, "{n1} & {n2}");

            set_c(p, curr, candidates[0]);

            curr = add_c(curr, d);
        }
    }
}

fn common_neighs(p: &Plane, g: &G, n1: usize, n2: usize) -> Vec<usize> {
    let mut res = Vec::new();
    for &v in &g[&n1] {
        if !has_n(p, v) && g[&n2].contains(&v) {
            res.push(v);
        }
    }
    res
}

fn add_c(c: C, d: C) -> C {
    (c.0 + d.0, c.1 + d.1)
}

fn get_c(p: &Plane, c: C) -> usize {
    let (fwd, _) = p;
    *fwd.get(&c).unwrap()
}

fn has_n(p: &Plane, n: usize) -> bool {
    let (_, rev) = p;
    rev.contains_key(&n)
}

fn get_n(p: &Plane, n: usize) -> C {
    let (_, rev) = p;
    *rev.get(&n).unwrap()
}

fn set_c(p: &mut Plane, c: C, n: usize) {
    let (fwd, rev) = p;

    assert!(!fwd.contains_key(&c));
    assert!(!rev.contains_key(&n));

    fwd.insert(c, n);
    rev.insert(n, c);
}

fn center(g: &G) -> usize {
    let mut q: VecDeque<usize> = VecDeque::new();
    let mut seen: HashSet<usize> = HashSet::new();

    for &node in g.keys() {
        if g[&node].len() < 4 {
            q.push_back(node);
            seen.insert(node);
        }
    }

    while !q.is_empty() {
        if q.len() == 1 {
            return q.pop_front().unwrap();
        }

        for _ in 0..q.len() {
            let node = q.pop_front().unwrap();
            for &neigh in g[&node].iter() {
                if seen.insert(neigh) {
                    q.push_back(neigh);
                }
            }
        }
    }

    unreachable!()
}

type G = BTreeMap<usize, Vec<usize>>;

fn parse(s: &str) -> G {
    let mut g = BTreeMap::new();

    for line in s.lines() {
        let (from, tos) = line.split_once('-').unwrap();

        let from = from.parse().unwrap();
        for to in tos.split(',') {
            let to = to.parse().unwrap();
            g.entry(from).or_insert(Vec::new()).push(to);
            g.entry(to).or_insert(Vec::new()).push(from);
        }
    }

    g
}
