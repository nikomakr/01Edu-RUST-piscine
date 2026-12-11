pub fn delete_and_backspace(s: &mut String) {
    let mut out: Vec<char> = Vec::new();
    let mut pending_deletes = 0;
    for c in s.chars() {
        match c {
            '-' => {
                out.pop();
            }
            '+' => pending_deletes += 1,
            _ if pending_deletes > 0 => pending_deletes -= 1,
            _ => out.push(c),
        }
    }
    *s = out.into_iter().collect();
}

pub fn do_operations(v: &mut [String]) {
    for item in v.iter_mut() {
        let idx = item[1..]
            .find(|c| c == '+' || c == '-')
            .map(|i| i + 1)
            .expect("operator not found");
        let a: i64 = item[..idx].parse().expect("invalid left operand");
        let b: i64 = item[idx + 1..].parse().expect("invalid right operand");
        let result = if item.as_bytes()[idx] == b'+' { a + b } else { a - b };
        *item = result.to_string();
    }
}
