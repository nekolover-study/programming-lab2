use crate::hash::Chain;
use lab2::Array;
use std::fs;

#[derive(Default)]
pub struct Set {
    table: Chain,
}
impl Set {
    pub fn has(&self, k: &str) -> bool {
        self.table.get(k).is_some()
    }
    pub fn add(&mut self, k: &str) {
        self.table.put(k.into(), 1)
    }
    pub fn del(&mut self, k: &str) {
        self.table.del(k);
    }
    pub fn keys(&self) -> Vec<&str> {
        let mut a: Array<&str> = Array::default();
        for k in self.table.keys() {
            a.push(k)
        }
        a.sort();
        a.slice().to_vec()
    }
}

pub fn execute(a: &[String]) -> Result<(), Box<dyn std::error::Error>> {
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
    Ok(())
}
