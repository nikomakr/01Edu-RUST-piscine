pub fn arrange_phrase(phrase: &str) -> String {
    let mut words: Vec<(u32, String)> = phrase
        .split_whitespace()
        .map(|word| {
            let position = word.chars().find_map(|c| c.to_digit(10)).unwrap_or(0);
            let text: String = word.chars().filter(|c| !c.is_ascii_digit()).collect();
            (position, text)
        })
        .collect();
    words.sort_by_key(|(position, _)| *position);
    words
        .into_iter()
        .map(|(_, text)| text)
        .collect::<Vec<String>>()
        .join(" ")
}
