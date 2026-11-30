use sha2_rs::*;
use std::io::{self, Write};
use std::process::exit;

fn main() {
    let input_file_path = std::env::args().nth(1).unwrap_or("-".to_owned());

    let mut reader = match create_reader(&input_file_path) {
        Ok(r) => r,
        Err(e) => {
            let _ = writeln!(
                io::stderr(),
                "{}: {}: {}",
                std::env::args().next().unwrap(),
                input_file_path,
                e
            );
            exit(1);
        }
    };

    let out = get_sha256_hash(&mut reader)
        .iter()
        .map(|i| format!("{i:02x}"))
        .collect::<String>();
    let _ = writeln!(io::stdout(), "{out}  {input_file_path}");
}
