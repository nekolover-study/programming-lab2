mod hash;
use hash::*;
use lab1::{Array, Stack};
use std::{
    fs,
    io::{self, Read},
    time::Instant,
};
#[derive(Default)]
struct Set {
    table: Chain,
}
impl Set {
    fn has(&self, k: &str) -> bool {
        self.table.get(k).is_some()
    }
    fn add(&mut self, k: &str) {
        self.table.put(k.into(), 1)
    }
    fn del(&mut self, k: &str) {
        self.table.del(k);
    }
    fn keys(&self) -> Vec<&str> {
        let mut a: Array<&str> = Array::default();
        for k in self.table.keys() {
            a.push(k)
        }
        a.sort();
        a.slice().to_vec()
    }
}
fn brackets(s: &str) -> String {
    let mut open = Stack::<usize>::default();
    let mut skip = vec![false; s.len()];
    for (i, c) in s.char_indices() {
        match c {
            '(' => open.push(i),
            ')' if open.pop().is_none() => skip[i] = true,
            _ => {}
        }
    }
    while let Some(i) = open.pop() {
        skip[i] = true
    }
    s.char_indices()
        .filter_map(|(i, c)| (!skip[i]).then_some(c))
        .collect()
}
fn best(input: &str) {
    let mut sets = Array::<Set>::default();
    for row in input.lines() {
        let mut set = Set::default();
        for x in row.split_whitespace() {
            set.add(&x.parse::<u64>().unwrap().to_string())
        }
        sets.push(set)
    }
    let mut ans = (0, 1, Vec::new());
    let a = sets.slice();
    assert!(a.len() >= 2);
    for i in 0..a.len() {
        let keys = a[i].keys();
        for (j, b) in a.iter().enumerate().skip(i + 1) {
            let common: Vec<_> = keys.iter().copied().filter(|x| b.has(x)).collect();
            if common.len() >= ans.2.len() {
                ans = (i, j, common)
            }
        }
    }
    println!(
        "{} | {} => {} ({})",
        a[ans.0].keys().join(" "),
        a[ans.1].keys().join(" "),
        ans.2.join(" "),
        ans.2.len()
    )
}
fn pyramid(s: &str) -> u64 {
    let mut it = s.split_whitespace().map(|x| x.parse::<u64>().unwrap());
    let mut a = Array::default();
    let n = it.next().unwrap();
    assert!((1..=100000).contains(&n));
    for _ in 0..n {
        a.push((it.next().unwrap(), it.next().unwrap()))
    }
    a.sort();
    let mut last = 0;
    let mut total = 0;
    for &(w, h) in a.slice().iter().rev() {
        if w != last {
            last = w;
            total += h
        }
    }
    total
}
#[derive(Default)]
struct Node {
    x: i64,
    kids: [Option<usize>; 2],
}
fn view(s: &str) {
    let mut tree = Array::<Node>::default();
    let mut right = Vec::new();
    for x in s.split_whitespace().map(|x| x.parse::<i64>().unwrap()) {
        let mut p = 0;
        while p < tree.size() {
            let next_index = tree.size();
            let n = tree.at(p).unwrap();
            if x == n.x {
                break;
            }
            let edge = &mut n.kids[usize::from(x > n.x)];
            if let Some(i) = *edge {
                p = i
            } else {
                *edge = Some(next_index);
                p = tree.size()
            }
        }
        if p == tree.size() {
            tree.push(Node {
                x,
                ..Default::default()
            })
        }
    }
    if tree.size() != 0 {
        let mut stack = Stack::default();
        stack.push((0, 0));
        while let Some((i, d)) = stack.pop() {
            let n = &tree.slice()[i];
            if right.len() == d {
                right.push(n.x.to_string())
            }
            for j in n.kids.into_iter().flatten() {
                stack.push((j, d + 1))
            }
        }
    }
    println!("{}", right.join(" "))
}
fn compare(n: usize) {
    let mut a = Array::default();
    for i in 0..n {
        a.push(format!("k{}", i * 7919))
    }
    macro_rules! run {
        ($t:ty) => {{
            let mut h = <$t>::default();
            let t = Instant::now();
            for (i, k) in a.slice().iter().enumerate() {
                h.put(k.clone(), i as i64)
            }
            let insert = t.elapsed();
            let t = Instant::now();
            for (i, k) in a.slice().iter().enumerate() {
                assert_eq!(h.get(k), Some(i as i64))
            }
            let read = t.elapsed();
            let t = Instant::now();
            for k in a.slice() {
                assert!(h.del(k))
            }
            println!(
                "{} {} {} {} {} us",
                stringify!($t),
                n,
                insert.as_micros(),
                read.as_micros(),
                t.elapsed().as_micros()
            );
        }};
    }
    run!(Chain);
    run!(Cuckoo)
}
#[derive(Default)]
struct Entry {
    key: i64,
    value: i64,
    freq: usize,
    time: usize,
}
struct Lfu {
    cap: usize,
    items: Array<Entry>,
}
impl Lfu {
    fn new(cap: usize) -> Self {
        Self {
            cap,
            items: Array::default(),
        }
    }
    fn access(&mut self, k: i64, v: Option<i64>, t: usize) -> i64 {
        if let Some(i) = self.items.slice().iter().position(|e| e.key == k) {
            let e = self.items.at(i).unwrap();
            e.freq += 1;
            e.time = t;
            if let Some(x) = v {
                e.value = x
            }
            return e.value;
        }
        if let Some(value) = v.filter(|_| self.cap > 0) {
            if self.items.size() == self.cap {
                let i = self
                    .items
                    .slice()
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, e)| (e.freq, e.time))
                    .unwrap()
                    .0;
                self.items.erase(i);
            }
            self.items.push(Entry {
                key: k,
                value,
                freq: 1,
                time: t,
            })
        }
        -1
    }
}
fn lfu(s: &str) {
    let mut it = s.split_whitespace();
    let mut next = || it.next().unwrap();
    let mut h = Lfu::new(next().parse().unwrap());
    let count: usize = next().parse().unwrap();
    let mut ans = vec![];
    for t in 0..count {
        let op = next();
        let k = next().parse().unwrap();
        match op {
            "SET" => {
                h.access(k, Some(next().parse().unwrap()), t);
            }
            "GET" => ans.push(h.access(k, None, t).to_string()),
            _ => panic!("GET or SET"),
        }
    }
    println!("{}", ans.join(" "))
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() == 5 && a[1] == "--file" && a[3] == "--query" {
        let mut set = Set::default();
        if std::path::Path::new(&a[2]).try_exists()? {
            for k in fs::read_to_string(&a[2])?.lines() {
                set.add(k)
            }
        }
        let parts: Vec<_> = a[4].split_whitespace().collect();
        let [op, k] = parts[..] else {
            return Err("operation key".into());
        };
        match op {
            "SETADD" => set.add(k),
            "SETDEL" => set.del(k),
            "SET_AT" => {
                println!("{}", if set.has(k) { "TRUE" } else { "FALSE" });
                return Ok(());
            }
            _ => return Err("operation".into()),
        }
        fs::write(&a[2], set.keys().join("\n"))?;
        println!("OK");
        return Ok(());
    }
    let mut s = String::new();
    io::stdin().read_to_string(&mut s)?;
    match a.get(1).map(String::as_str).unwrap_or("") {
        "brackets" => println!("{}", brackets(s.trim_end())),
        "sets" => best(&s),
        "pyramid" => println!("{}", pyramid(&s)),
        "view" => view(&s),
        "hash" => compare(s.trim().parse()?),
        "fold" => {
            let k = s.trim();
            let mut table = Chain::default();
            let mut keys = Array::default();
            keys.push(k);
            for key in keys.slice() {
                table.put(key.to_string(), fold(key) as i64)
            }
            println!(
                "{} slot={} value={}",
                fold(k),
                fold(k) % 16,
                table.get(k).unwrap()
            )
        }
        "lfu" => lfu(&s),
        _ => return Err("brackets sets pyramid view hash fold lfu".into()),
    }
    Ok(())
}
