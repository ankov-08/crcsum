mod checksum;

use checksum::{adler32, crc32, Algorithm};
use std::env;
use std::fs;
use std::process::ExitCode;

const USAGE: &str = r"usage: crc <file> [--algo crc32|adler32]

Compute a checksum for a file.

options:
  --algo <name>  crc32 (default) or adler32
  -h, --help     show this help
";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut path: Option<String> = None;
    let mut algorithm = Algorithm::Crc32;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--algo" => {
                let value = args.next().ok_or("--algo needs a value")?;
                algorithm = Algorithm::parse(&value)?;
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown flag: {flag}"));
            }
            value => {
                if path.is_some() {
                    return Err("only one input file is supported".to_string());
                }
                path = Some(value.to_string());
            }
        }
    }

    let path = path.ok_or("missing input file")?;
    let data = fs::read(&path).map_err(|err| format!("cannot read {path}: {err}"))?;
    let digest = match algorithm {
        Algorithm::Crc32 => crc32(&data),
        Algorithm::Adler32 => adler32(&data),
    };

    println!("{}  {:08x}  {}", algorithm.name(), digest, path);
    Ok(())
}
