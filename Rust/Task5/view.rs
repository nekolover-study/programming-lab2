use lab2::{Array, Stack};

#[derive(Default)]
struct Node {
    x: i64,
    kids: [Option<usize>; 2],
}
pub fn view(s: &str) {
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
