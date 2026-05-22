use std::io::{self, Write};

fn main() {
    let mut list: Vec<String> = Vec::new();

    loop {
        let mut input = String::new();

        print!("> ");
        io::stdout().flush().unwrap();

        io::stdin().read_line(&mut input).unwrap();
        let cmd = input.trim().split(' ').collect::<Vec<&str>>();

        match cmd[0] {
            "add" => {
                list.push(cmd[1..].join(" "));
                println!("added!");
            }
            "list" => {
                println!("{}", list.join("\n"));
            }
            "exit" => {
                break;
            }
            _ => {
                println!("{}: not found", cmd[0]);
            }
        }
    }
}
