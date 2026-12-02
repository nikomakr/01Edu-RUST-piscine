use std::io;

fn main() {
    let riddle = "I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?";
    let mut trials = 0;

    loop {
        println!("{}", riddle);

        let mut answer = String::new();
        let bytes = io::stdin().read_line(&mut answer).unwrap();
        if bytes == 0 {
            break;
        }
        trials += 1;

        let cleaned = answer.trim().to_lowercase();
        if cleaned == "the letter e" {
            println!("Number of trials: {}", trials);
            break;
        }
    }
}
