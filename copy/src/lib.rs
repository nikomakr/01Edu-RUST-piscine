pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    (c, (c as f64).exp(), (c.unsigned_abs() as f64).ln())
}

pub fn str_function(a: String) -> (String, String) {
    let exp_values: Vec<String> = a
        .split_whitespace()
        .filter_map(|n| n.parse::<f64>().ok())
        .map(|n| n.exp().to_string())
        .collect();
    (a.clone(), exp_values.join(" "))
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let logs = b
        .iter()
        .map(|&n| (n.unsigned_abs() as f64).ln())
        .collect();
    (b, logs)
}
