use std::fs::File;
use std::io::{self, BufReader, Error, ErrorKind, Read, Write};
use std::process::exit;

mod tests;

// This writes the global constantS `S` and `K`.
include!(concat!(env!("OUT_DIR"), "/consts.rs"));

#[allow(arithmetic_overflow)]
pub fn get_sha256_hash(reader: &mut BufReader<File>) -> [u8; 32] {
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
    let tmp = state
        .iter()
        .flat_map(|i| i.to_be_bytes())
        .collect::<Vec<u8>>();
    tmp.try_into().unwrap()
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
    block.extend(len.to_be_bytes());
    res.push(block.try_into().unwrap());
    res
}

#[inline(always)]
fn process_block(block: &[u8; 64], state: &mut [u32; 8]) {
    let mut w = [0u32; 64];
    block
        .as_chunks::<4>()
        .0
        .iter()
        .take(16)
        .enumerate()
        .for_each(|(i, n)| w[i] = u32::from_be_bytes(*n));

    // Extend
    for i in 16..64 {
        let s0 = (w[i - 15].rotate_right(7)) ^ (w[i - 15].rotate_right(18)) ^ (w[i - 15] >> 3);
        let s1 = (w[i - 2].rotate_right(17)) ^ (w[i - 2].rotate_right(19)) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16] + s0 + w[i - 7] + s1;
    }

    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h]: [u32; 8] = *state;

    // Compression loop
    for i in 0..64 {
        let s1: u32 = (e.rotate_right(6)) ^ (e.rotate_right(11)) ^ (e.rotate_right(25));
        let ch: u32 = (e & f) ^ ((!e) & g);
        let temp1: u32 = h + s1 + ch + K[i] + w[i];
        let s0: u32 = (a.rotate_right(2)) ^ (a.rotate_right(13)) ^ (a.rotate_right(22));
        let maj: u32 = (a & b) ^ (a & c) ^ (b & c);
        let temp2: u32 = s0 + maj;
        h = g;
        g = f;
        f = e;
        e = d + temp1;
        d = c;
        c = b;
        b = a;
        a = temp1 + temp2;
    }

    state[0] += a;
    state[1] += b;
    state[2] += c;
    state[3] += d;
    state[4] += e;
    state[5] += f;
    state[6] += g;
    state[7] += h;
}
