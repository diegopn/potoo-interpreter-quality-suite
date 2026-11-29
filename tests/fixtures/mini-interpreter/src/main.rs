use std::io::{self, Read, Write};
use std::time::Duration;

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("args") => {
            println!("{}", std::env::current_dir().unwrap().display());
            for arg in args {
                println!("{arg}");
            }
        }
        Some("stdin") => {
            let mut input = String::new();
            io::stdin().read_to_string(&mut input).unwrap();
            print!("{input}");
        }
        Some("streams") => {
            print!("standard output");
            io::stdout().flush().unwrap();
            eprint!("standard error");
            io::stderr().flush().unwrap();
            std::process::exit(7);
        }
        Some("sleep") => loop {
            std::thread::sleep(Duration::from_secs(1));
        },
        Some("spawn-holder") => {
            std::process::Command::new(std::env::current_exe().unwrap())
                .arg("hold-stream")
                .spawn()
                .unwrap();
        }
        Some("hold-stream") => std::thread::sleep(Duration::from_secs(2)),
        Some("flood") => loop {
            println!("0123456789");
        },
        _ => println!("fixture output"),
    }
}
