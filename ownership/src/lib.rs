pub fn first_subword(mut s: String) -> String {
    let end = s
        .char_indices()
        .find(|&(i, c)| c == '_' || (i > 0 && c.is_uppercase()))
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    s.truncate(end);
    s
}
