mod hexdump;

use std::env;
use std::io::{self, Write};
use std::path::Path;

use hexdump::{dump_path, parse_width, DEFAULT_WIDTH};

fn main() {
    let mut args = env::args().skip(1);
    if let Err(message) = run(&mut args) {
        eprintln!("hexd: {message}");
        std::process::exit(1);
    }
}

fn run<I>(args: &mut I) -> Result<(), String>
where
    I: Iterator<Item = String>,
{
    let mut path: Option<String> = None;
    let mut width = DEFAULT_WIDTH;
    let mut show_help = false;

    while let Some(arg) = args.next() {
        if arg == "-h" || arg == "--help" {
            show_help = true;
            break;
        } else if arg == "-w" || arg == "--width" {
            let raw = args.next().ok_or("missing value for --width")?;
            width = parse_width(&raw)?;
        } else if let Some(raw) = arg.strip_prefix("--width=") {
            width = parse_width(raw)?;
        } else if arg.starts_with('-') {
            return Err(format!("unknown option: {arg}"));
        } else if path.is_some() {
            return Err("expected exactly one input file".to_string());
        } else {
            path = Some(arg);
        }
    }

    if show_help {
        print_help();
        return Ok(());
    }

    let path = path.ok_or("missing input file")?;
    let mut stdout = io::stdout().lock();
    dump_path(Path::new(&path), width, &mut stdout)
        .map_err(|error| format!("{path}: {error}"))?;
    stdout.flush().map_err(|error| format!("stdout: {error}"))?;
    Ok(())
}

fn print_help() {
    println!("hexd - print a hexadecimal dump with an ASCII gutter");
    println!();
    println!("Usage: hexd <file> [--width N]");
    println!();
    println!("Options:");
    println!("  -w, --width N   bytes per line (1..=64, default 16)");
    println!("  -h, --help      show this help");
}
