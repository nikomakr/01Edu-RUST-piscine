use std::io;

fn main() {
    let riddle = "What walks on four legs in the morning, two at noon, and three in the evening?";
    let mut trials = 0;

    loop {
        println!("{}", riddle);

        let mut answer = String::new();
        io::stdin().read_line(&mut answer).unwrap();
        trials += 1;

        if answer.trim() == "the letter e" {
            println!("Number of trials: {}", trials);
            break;
        }
    }
}
