use lab2::Array;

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
pub fn lfu(s: &str) {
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
