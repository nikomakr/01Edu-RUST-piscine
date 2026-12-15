pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    s.split_whitespace()
        .map(|token| {
            let value = match token.strip_suffix('k') {
                Some(number) => number.parse::<f64>().expect("invalid number") * 1000.0,
                None => token.parse::<f64>().expect("invalid number"),
            };
            Box::new(value.round() as u32)
        })
        .collect()
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    a.into_iter().map(|b| *b).collect()
}
