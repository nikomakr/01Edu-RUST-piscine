use std::io;

fn main() {
    let riddle = "What walks on four legs in the morning, two at noon, and three in the evening?";
    let mut trials = 0;

    loop {
        println!("{}", riddle);

        let mut answer = String::new();
        let bytes = io::stdin().read_line(&mut answer).unwrap();
        if bytes == 0 {
            break;
        }
        trials += 1;

        if answer.trim().eq_ignore_ascii_case("human")
            || answer.trim().eq_ignore_ascii_case("a human")
        {
            println!("Number of trials: {}", trials);
            break;
        }
    }
}
