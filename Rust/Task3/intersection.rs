use crate::set::Set;
use lab2::Array;

pub fn best(input: &str) {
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
