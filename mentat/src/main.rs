// main code taken from the Rust Books

use std::env;
use std::process;

use mentat::Config;


fn main() {
    let config: Config = Config::build(env::args()).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {}", err);
        process::exit(1);
    });

    if let Err(e) = mentat::run(config) {
        println!("Application Error: {e}");
        process::exit(1);
    }
}

