use std::process::ExitCode;

use rlp_enc::{encode_hex, parse, parse_list};

const USAGE: &str = r"rlpenc - encode byte arrays as RLP hex

Usage:
  rlpenc [--scalar] <items>

Arguments:
  <items>    Comma separated hex atoms; square brackets nest lists

Options:
  --scalar   Encode a single item without wrapping it in a list
  -h, --help Print this help text

Examples:
  rlpenc 0x01,0x02,0x03
  rlpenc --scalar 0x646f67
  rlpenc 0x01,[0x02,0x03]
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("rlpenc: {}", message);
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let mut scalar = false;
    let mut atoms: Vec<&str> = Vec::new();
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{}", USAGE);
                return Ok(());
            }
            "--scalar" => scalar = true,
            other if other.starts_with("--") => {
                return Err(format!("unknown flag {}", other));
            }
            other => atoms.push(other),
        }
    }
    if atoms.is_empty() {
        return Err(String::from("missing input, try --help"));
    }
    let joined = atoms.join(" ");
    let item = if scalar {
        parse(&joined)
    } else {
        parse_list(&joined)
    }
    .map_err(|error| error.to_string())?;
    println!("{}", encode_hex(&item));
    Ok(())
}
