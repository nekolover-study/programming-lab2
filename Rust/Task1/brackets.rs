use lab2::Stack;

pub fn brackets(s: &str) -> String {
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
