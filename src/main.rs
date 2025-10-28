use clap::Parser;
use std::{fs, process};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// File to read
    filename: String,

    /// String or bytes to search for
    search: String,

    /// Context strings  size
    context: Option<usize>,
}

fn main() {
    let args = Args::parse();

    let filename = args.filename;
    let search: String = args.search;
    let context: usize = match args.context {
        Some(context) => context,
        None => 0,
    };
    println!("Searching for '{}' in '{}'", search, filename);

    if args.context != None {
        println!("Context length: {}", context);
    }

    let data = match fs::read(filename) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("Error reading from file : {}", e);
            process::exit(1);
            // Vec::<u8>::new()
        }
    };
    let mut positions = Vec::new();
    let mut i = 0;
    while i + search.len() <= data.len() {
        if &data[i..i + search.len()] == search.as_bytes() {
            positions.push(i);
        }
        i += 1
    }

    for pos in positions {
        let ipos: isize = pos as isize;
        let icontext: isize = context as isize;
        let mut line = String::new();
        let loop_start = if ipos - icontext < 0 {
            0
        } else {
            pos - context
        };
        let loop_end = if ipos + icontext >= data.len() as isize {
            data.len() - 1
        } else {
            pos + context
        };
        for i in loop_start..=loop_end {
            if i < data.len() {
                line.push(match is_printable_ascii(data[i]) {
                    true => data[i] as char,
                    false => '.',
                });
            }
        }
        println!("match@{}: [{}]", pos, line);
    }

    println!("");
}

fn is_printable_ascii(byte: u8) -> bool {
    byte.is_ascii_graphic() || byte == b' '
}
