use lab2::Array;

pub fn pyramid(s: &str) -> u64 {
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
