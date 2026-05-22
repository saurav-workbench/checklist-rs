use std::io::{self};

fn main() {
    let mut command = String::new();

    io::stdin().read_line(&mut command).unwrap();
    println!("{}", command.trim());
}
