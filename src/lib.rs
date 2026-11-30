use std::fs::File;
use std::io::{self, BufReader, Error, ErrorKind, Read, Write};
use std::process::exit;

mod tests;

// This writes the global constantS `S` and `K`.
include!(concat!(env!("OUT_DIR"), "/consts.rs"));

#[allow(arithmetic_overflow)]
pub fn get_sha256_hash(reader: &mut BufReader<File>) -> [u8; 256] {
    let mut state: [u32; 8] = H;
    let mut len: u128 = 0;
    let mut res = [0u8; 64];
    let remainder: Vec<u8>;
    loop {
        let read_bytes = reader.read(&mut res).unwrap_or_else(|e| {
            let _ = write!(io::stderr(), "Unexpected error while reading file: {:?}", e);
            exit(1);
        });
        len += read_bytes as u128;
        if read_bytes < 64 {
            remainder = res[0..read_bytes].to_vec();
            break;
        }
        process_block(&res, &mut state);
    }

    for block in get_footer(remainder, len) {
        process_block(&block, &mut state);
    }
    todo!("Convert to final output array")
}

pub fn create_reader(file_path: &str) -> std::io::Result<BufReader<File>> {
    let file = if file_path == "-" {
        File::open("/dev/stdin")?
    } else {
        File::open(file_path)?
    };
    if file.metadata()?.is_dir() {
        return Err(Error::new(ErrorKind::IsADirectory, "Is a directory"));
    }
    let reader = BufReader::with_capacity(32768, file); // 64 byte => 512 bit
    Ok(reader)
}

fn get_footer(block: Vec<u8>, len: u128) -> Vec<[u8; 64]> {
    let mut res: Vec<[u8; 64]> = vec![];
    let mut block = block.clone();
    let len = (len * 8) as u64;

    block.push(0b1000_0000_u8);

    // We do not have spacefor appending the length if the len of this block is over 56
    // bytes.. Therefore we add another empty block first.
    if block.len() > 56 {
        block.resize(64, 0u8);
        res.push(block.try_into().unwrap());
        block = vec![0u8; 56];
    } else {
        block.resize(56, 0u8);
    }
    block.extend(len.to_le_bytes());
    res.push(block.try_into().unwrap());
    res
}

#[inline(always)]
fn process_block(_block: &[u8; 64], _state: &mut [u32; 8]) {
    todo!("Extension + Compression loop")
}
