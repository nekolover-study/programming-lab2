use crate::hash::{fold, Chain, Cuckoo};
use lab2::Array;
use std::time::Instant;

pub fn compare(n: usize) {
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

pub fn folding(s: &str) {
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
