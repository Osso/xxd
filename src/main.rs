use std::io::{self, Read};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let reverse_plain = args.contains(&"-r".to_string()) && args.contains(&"-p".to_string());

    if reverse_plain {
        hex_to_binary();
        return;
    }

    binary_to_hex();
}

fn hex_to_binary() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let hex: String = input.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    for chunk in hex.as_bytes().chunks(2) {
        if chunk.len() == 2 {
            let hex_str = std::str::from_utf8(chunk).unwrap();
            let byte = u8::from_str_radix(hex_str, 16).unwrap();
            print!("{}", byte as char);
        }
    }
}

fn binary_to_hex() {
    let mut buffer = Vec::new();
    io::stdin().read_to_end(&mut buffer).unwrap();
    for byte in buffer {
        print!("{:02x}", byte);
    }
    println!();
}
