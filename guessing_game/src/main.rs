use std::io;

fn main() {
    println!("Guess the number!");
    println!("please input the number : ");

    let guess: String = String::new();

    io::stdin().read_line(guess);
    println!(guess)
}
