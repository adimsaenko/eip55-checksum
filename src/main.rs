use std::env;
use std::process;

use eip55::checksum;

fn print_usage() {
    println!("usage: eip55 checksum <address>");
    println!();
    println!("Checksum an Ethereum address with EIP-55 mixed-case rules.");
    println!("The address may include a 0x prefix.");
}

fn fail(message: &str) -> ! {
    eprintln!("error: {message}");
    process::exit(2);
}

fn main() {
    let mut args = env::args().skip(1);
    let command = args.next();

    match command.as_deref() {
        Some("checksum") => {
            let address = match args.next() {
                Some(value) => value,
                None => fail("missing address"),
            };
            if args.next().is_some() {
                fail("too many arguments");
            }
            match checksum(&address) {
                Ok(value) => println!("{value}"),
                Err(error) => fail(&error.to_string()),
            }
        }
        Some("--help") | Some("-h") => print_usage(),
        Some(other) => fail(&format!("unknown command: {other}")),
        None => fail("missing command"),
    }
}
