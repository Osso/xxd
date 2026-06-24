#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

use std::fs::File;
use std::io::{self, BufWriter, Read, Write};

#[cfg_attr(coverage_nightly, coverage(off))]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let reverse_plain = args.contains(&"-r".to_string()) && args.contains(&"-p".to_string());

    if reverse_plain {
        hex_to_binary();
        return;
    }

    // Find the filename argument (skip flags)
    let filename = args.iter().skip(1).find(|a| !a.starts_with('-'));

    let result = match filename {
        Some(path) => {
            let file = File::open(path).unwrap_or_else(|e| {
                eprintln!("xxd: {}: {}", path, e);
                std::process::exit(1);
            });
            binary_to_hex(file)
        }
        None => binary_to_hex(io::stdin()),
    };

    if let Err(e) = result {
        if e.kind() != io::ErrorKind::BrokenPipe {
            eprintln!("xxd: {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg_attr(coverage_nightly, coverage(off))]
fn hex_to_binary() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let stdout = io::stdout().lock();
    let mut out = BufWriter::new(stdout);
    let _ = hex_to_binary_writer(&input, &mut out);
}

fn hex_to_binary_writer<W: Write>(input: &str, out: &mut W) -> io::Result<()> {
    let hex: String = input.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    for chunk in hex.as_bytes().chunks(2) {
        if chunk.len() == 2 {
            let hex_str = std::str::from_utf8(chunk).unwrap();
            let byte = u8::from_str_radix(hex_str, 16).unwrap();
            out.write_all(&[byte])?;
        }
    }
    Ok(())
}

#[cfg_attr(coverage_nightly, coverage(off))]
fn binary_to_hex<R: Read>(input: R) -> io::Result<()> {
    let stdout = io::stdout().lock();
    let mut out = BufWriter::new(stdout);
    binary_to_hex_writer(input, &mut out)
}

fn binary_to_hex_writer<R: Read, W: Write>(mut input: R, out: &mut W) -> io::Result<()> {
    let mut buffer = [0u8; 16];
    let mut offset: usize = 0;

    loop {
        let n = input.read(&mut buffer)?;
        if n == 0 {
            break;
        }

        // Offset
        write!(out, "{:08x}: ", offset)?;

        // Hex pairs
        for i in 0..16 {
            if i < n {
                write!(out, "{:02x}", buffer[i])?;
            } else {
                write!(out, "  ")?;
            }
            if i % 2 == 1 {
                write!(out, " ")?;
            }
        }

        // ASCII
        write!(out, " ")?;
        for i in 0..n {
            let b = buffer[i];
            if b >= 0x20 && b <= 0x7e {
                write!(out, "{}", b as char)?;
            } else {
                write!(out, ".")?;
            }
        }
        writeln!(out)?;

        offset += n;
    }

    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_to_hex_formats_short_line_with_padding_and_ascii() {
        let mut output = Vec::new();

        binary_to_hex_writer(&b"hello\n"[..], &mut output).unwrap();

        assert_eq!(
            String::from_utf8(output).unwrap(),
            "00000000: 6865 6c6c 6f0a                           hello.\n"
        );
    }

    #[test]
    fn binary_to_hex_formats_multiple_lines_with_offsets() {
        let input = b"abcdefghijklmnopqr";
        let mut output = Vec::new();

        binary_to_hex_writer(&input[..], &mut output).unwrap();

        assert_eq!(
            String::from_utf8(output).unwrap(),
            "00000000: 6162 6364 6566 6768 696a 6b6c 6d6e 6f70  abcdefghijklmnop\n00000010: 7172                                     qr\n"
        );
    }

    #[test]
    fn hex_to_binary_ignores_non_hex_characters_and_odd_nibble() {
        let mut output = Vec::new();

        hex_to_binary_writer("68 65\n6c:6c-6f!", &mut output).unwrap();

        assert_eq!(output, b"hello");
    }
}
