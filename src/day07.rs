use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io::{self, Read, Write},
};

fn main() {
    let mut stdout = io::BufWriter::new(io::stdout().lock());

    let mut stdin = String::new();
    io::stdin().lock().read_to_string(&mut stdin).unwrap();

    solve1(&stdin, &mut stdout);
    //solve2(&stdin, &mut stdout);
}

fn solve1<W>(stdin: &str, stdout: &mut W)
where
    W: Write,
{
    let (g, mut e, names) = parse(stdin);

    let mut aliases = uf_new(&names);
    fill_aliases(&mut aliases, &names, &g);
    let g = collapse(&g, &mut aliases, &names);

    let shovel = uf_find(&mut aliases, "SHOVEL");
    eval(&g, &mut e, &mut BTreeSet::new(), &mut aliases, &shovel);

    let res = e.get(&shovel).unwrap();
    writeln!(stdout, "{},{}", res.0, res.1).unwrap();
}

fn solve2<W>(stdin: &str, stdout: &mut W)
where
    W: Write,
{
    let (g, mut e, names) = parse(stdin);

    let mut aliases = uf_new(&names);
    fill_aliases(&mut aliases, &names, &g);

    let g = collapse(&g, &mut aliases, &names);
    let mut e = collapse_e(&e, &mut aliases);

    let x = uf_find(&mut aliases, "X");
    eval2(&g, &mut e, &x);

    let res = e.get(&x).unwrap();
    writeln!(stdout, "{},{}", res.0, res.1).unwrap();
}

fn eval2(g: &G, exact: &mut BTreeMap<String, C>, x: &str) {
    let mut q: VecDeque<String> = VecDeque::new();

    for name in exact.keys() {
        q.push_back(name.clone());
    }

    while !q.is_empty() {
        if exact.contains_key(x) {
            return;
        }

        let name = q.pop_front().unwrap();

        if !exact.contains_key(&name) {
            for dep in g.get(&name).unwrap() {
                match dep {
                    Dep::From(x, d) if exact.contains_key(x) => {
                        exact.insert(name.clone(), add(*exact.get(x).unwrap(), *d));
                        break;
                    }
                    Dep::Between(x, y) if exact.contains_key(x) && exact.contains_key(y) => {
                        exact.insert(
                            name.clone(),
                            between(*exact.get(x).unwrap(), *exact.get(y).unwrap()),
                        );
                        break;
                    }
                    _ => {}
                }
            }
        }

        if !exact.contains_key(&name) {
            for dep in g.get(&name).unwrap() {
                match dep {
                    Dep::From(x, d) if !exact.contains_key(x) => {
                        q.push_back(x.clone());
                    }
                    Dep::LeftOrRight(x, y) | Dep::Between(x, y) => {
                        if !exact.contains_key(x) {
                            q.push_back(x.clone());
                        }
                        if !exact.contains_key(y) {
                            q.push_back(y.clone());
                        }
                    }
                    _ => {}
                }
            }

            q.push_back(name.clone());
            continue;
        }

        for dep in g.get(&name).unwrap() {
            match dep {
                Dep::From(x, d) if !exact.contains_key(x) => {
                    q.push_front(x.clone());
                }
                Dep::LeftOrRight(x, y) => {
                    if exact.contains_key(x) && !exact.contains_key(y) {
                        q.push_front(y.clone());
                    }
                    if !exact.contains_key(x) && exact.contains_key(y) {
                        q.push_front(x.clone());
                    }
                }
                _ => {}
            }
        }
    }
}

fn eval(
    g: &G,
    exact: &mut BTreeMap<String, C>,
    in_progress: &mut BTreeSet<String>,
    aliases: &mut UF,
    target: &str,
) {
    let target = uf_find(aliases, target);

    if in_progress.contains(&target) || exact.contains_key(&target) {
        return;
    }

    in_progress.insert(target.clone());

    let mut to_eval = Vec::new();

    for dep in g.get(&target).unwrap() {
        match dep {
            Dep::From(from, _) => {
                to_eval.push(uf_find(aliases, from));
            }
            Dep::Between(from, to) => {
                to_eval.push(uf_find(aliases, from));
                to_eval.push(uf_find(aliases, to));
            }
            Dep::LeftOrRight(x, y) => {
                to_eval.push(uf_find(aliases, x));
                to_eval.push(uf_find(aliases, y));
            }
        }
    }

    for v in &to_eval {
        eval(g, exact, in_progress, aliases, v);
    }

    for dep in g.get(&target).unwrap() {
        match dep {
            Dep::From(from, d) => {
                if let Some(e) = exact.get(&uf_find(aliases, from)) {
                    exact.insert(target.clone(), add(*e, *d));
                }
            }
            Dep::Between(from, to) => {
                if let Some(f) = exact.get(&uf_find(aliases, from))
                    && let Some(t) = exact.get(&uf_find(aliases, to))
                {
                    exact.insert(target.clone(), between(*f, *t));
                }
            }
            Dep::LeftOrRight(x, y) => {
                //dbg!("HEYHEY", &target);
            }
        }
    }

    assert!(exact.contains_key(&target), "{}", &target);
}

fn collapse_e(e: &BTreeMap<String, C>, aliases: &mut UF) -> BTreeMap<String, C> {
    let mut res = BTreeMap::new();

    for (name, c) in e {
        let alias = uf_find(aliases, name);
        assert!(res.insert(alias, *c).is_none());
    }

    res
}

fn collapse(g: &G, aliases: &mut UF, names: &BTreeSet<String>) -> G {
    let mut new_g = G::new();

    for name in names {
        let aliased_name = uf_find(aliases, name);
        let aliased_deps = alias_deps(g.get(name).unwrap(), aliases);

        let acc = new_g.entry(aliased_name).or_insert(Vec::new());

        for dep in aliased_deps {
            if !acc.contains(&dep) {
                acc.push(dep);
            }
        }
    }

    new_g
}

fn alias_deps(deps: &Vec<Dep>, aliases: &mut UF) -> Vec<Dep> {
    let mut res = Vec::new();

    for dep in deps {
        res.push(match dep {
            Dep::From(from, d) => Dep::From(uf_find(aliases, from), *d),
            Dep::Between(from, to) => Dep::Between(uf_find(aliases, from), uf_find(aliases, to)),
            Dep::LeftOrRight(from, to) => {
                Dep::LeftOrRight(uf_find(aliases, from), uf_find(aliases, to))
            }
        });
    }

    res
}

fn fill_aliases(aliases: &mut UF, names: &BTreeSet<String>, g: &G) {
    for name in names {
        let name_deps = g.get(name).unwrap();

        for dep1 in name_deps {
            for dep2 in name_deps {
                if dep1 == dep2 {
                    continue;
                }

                if let Dep::Between(x1, y1) = dep1
                    && let Dep::Between(x2, y2) = dep2
                {
                    if x1 == x2 {
                        uf_union(aliases, y1.clone(), y2.clone());
                    } else if x1 == y2 {
                        uf_union(aliases, y1.clone(), x2.clone());
                    } else if x2 == y1 {
                        uf_union(aliases, x1.clone(), y2.clone());
                    } else if x2 == y2 {
                        uf_union(aliases, x1.clone(), y1.clone());
                    }
                }

                if let Dep::From(x1, d1) = dep1
                    && let Dep::From(x2, d2) = dep2
                {
                    if d1 == d2 {
                        uf_union(aliases, x1.clone(), x2.clone());
                    }
                }
            }
        }

        for other in names {
            if other == name {
                continue;
            }

            let other_deps = g.get(other).unwrap();

            for d1 in name_deps {
                for d2 in other_deps {
                    match (d1, d2) {
                        (Dep::From(from1, d1), Dep::From(from2, d2)) => {
                            if from1 == from2 && d1 == d2 {
                                uf_union(aliases, name.to_string(), other.to_string());
                            }
                        }
                        (Dep::Between(from1, to1), Dep::Between(from2, to2)) => {
                            if from1 == to1 && from2 == to2 {
                                uf_union(aliases, name.to_string(), other.to_string());
                            }
                        }
                        (Dep::LeftOrRight(from1, to1), Dep::LeftOrRight(from2, to2)) => {
                            if from1 == to1 && from2 == to2 {
                                uf_union(aliases, name.to_string(), other.to_string());
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

type UF = BTreeMap<String, String>;

fn uf_new(vs: &BTreeSet<String>) -> UF {
    let mut uf = UF::new();

    for v in vs {
        uf.insert(v.clone(), v.clone());
    }

    uf
}

fn uf_find(uf: &mut UF, v: &str) -> String {
    let pv = uf.get(v).unwrap().to_string();
    if v != pv {
        let ppv = uf_find(uf, &pv);
        uf.insert(v.to_string(), ppv);
    }
    uf.get(v).unwrap().to_string()
}

fn uf_union(uf: &mut UF, v1: String, v2: String) {
    let p1 = uf_find(uf, &v1);
    let p2 = uf_find(uf, &v2);
    if p1 != p2 {
        uf.insert(p1, p2);
    }
}

fn parse(s: &str) -> (G, BTreeMap<String, C>, BTreeSet<String>) {
    let mut g = BTreeMap::new();
    let mut e = BTreeMap::new();
    let mut names = BTreeSet::new();

    for l in s.lines() {
        let mut it = l.split_ascii_whitespace();
        let name = it.next().unwrap().to_string();

        names.insert(name.clone());

        if l.contains("is at") {
            it.next();
            it.next();
            let (rawx, rawy) = it.next().unwrap().split_once(',').unwrap();
            e.insert(name, (rawx.parse().unwrap(), rawy.parse().unwrap()));
        } else if l.contains("is between") {
            it.next();
            it.next();

            let mut x = it.next().unwrap().to_string();
            it.next();
            let mut y = it.next().unwrap().to_string();

            if x > y {
                (x, y) = (y, x);
            }

            names.insert(x.clone());
            names.insert(y.clone());

            g.entry(name.clone())
                .or_insert(Vec::new())
                .push(Dep::Between(x.clone(), y.clone()));

            let (mut l, mut r) = (name.clone(), y.clone());
            if l > r {
                (l, r) = (r, l);
            }

            g.entry(x.clone())
                .or_insert(Vec::new())
                .push(Dep::LeftOrRight(l, r));

            let (mut l, mut r) = (name.clone(), x.clone());
            if l > r {
                (l, r) = (r, l);
            }

            g.entry(y.clone())
                .or_insert(Vec::new())
                .push(Dep::LeftOrRight(l, r));
        } else {
            it.next();
            let (dx, dy) = it.next().unwrap().split_once(',').unwrap();
            let d: C = (dx.parse().unwrap(), dy.parse().unwrap());
            it.next();
            let from = it.next().unwrap().to_string();
            names.insert(from.clone());

            g.entry(name.clone())
                .or_insert(Vec::new())
                .push(Dep::From(from.clone(), d));

            g.entry(from)
                .or_insert(Vec::new())
                .push(Dep::From(name, inv(d)));
        }
    }

    (g, e, names)
}

type C = (isize, isize);

fn inv(c: C) -> C {
    (-c.0, -c.1)
}

fn add(c: C, d: C) -> C {
    (c.0 + d.0, c.1 + d.1)
}

fn between(c1: C, c2: C) -> C {
    (isize::midpoint(c1.0, c2.0), isize::midpoint(c1.1, c2.1))
}

#[derive(Debug, PartialEq, Eq)]
enum Dep {
    From(String, C),
    Between(String, String),
    LeftOrRight(String, String),
}

type G = BTreeMap<String, Vec<Dep>>;
