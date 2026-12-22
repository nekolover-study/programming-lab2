#[path = "Task6/benchmark.rs"]
mod benchmark;
#[path = "Task1/brackets.rs"]
mod brackets;
#[path = "Task6/hash.rs"]
mod hash;
#[path = "Task3/intersection.rs"]
mod intersection;
#[path = "Task7/lfu.rs"]
mod lfu;
#[path = "Task4/pyramid.rs"]
mod pyramid;
#[path = "Task2/set.rs"]
mod set;
#[path = "Task5/view.rs"]
mod view;
use std::io::{self, Read};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() == 5 && a[1] == "--file" && a[3] == "--query" {
        return set::execute(&a);
    }
    let mut s = String::new();
    io::stdin().read_to_string(&mut s)?;
    match a.get(1).map(String::as_str).unwrap_or("") {
        "brackets" => println!("{}", brackets::brackets(s.trim_end())),
        "sets" => intersection::best(&s),
        "pyramid" => println!("{}", pyramid::pyramid(&s)),
        "view" => view::view(&s),
        "hash" => benchmark::compare(s.trim().parse()?),
        "fold" => benchmark::folding(&s),
        "lfu" => lfu::lfu(&s),
        _ => return Err("brackets sets pyramid view hash fold lfu".into()),
    }
    Ok(())
}
