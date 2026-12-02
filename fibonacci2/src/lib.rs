pub fn fibonacci(n: u32) -> u32 {
    let (mut a, mut b): (u64, u64) = (0, 1);
    for _ in 0..n {
        let next = a + b;
        a = b;
        b = next;
    }
    a as u32
}
