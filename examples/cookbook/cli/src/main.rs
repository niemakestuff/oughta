//! wordcount FILE: prints how many words FILE has.

use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: wordcount FILE");
        return ExitCode::from(2);
    };
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            println!("{}", text.split_whitespace().count());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("wordcount: {path}: {e}");
            ExitCode::from(1)
        }
    }
}
