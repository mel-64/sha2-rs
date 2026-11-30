#[cfg(test)]
mod tests {
    use std::io::{self, BufReader, Error, Seek, Write};
    use tempfile::tempfile;

    fn get_byte_hash(bytes: &[u8]) -> Result<u128, Error> {
        let mut tempfile = tempfile()?;
        tempfile.write(bytes)?;
        tempfile.flush()?;
        tempfile.seek(io::SeekFrom::Start(0))?;
        let mut reader = BufReader::new(tempfile);
        Ok(crate::get_sha256_hash(&mut reader))
    }

    #[test]
    fn txt() {
        assert_eq!(
            "d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592",
            format!(
                "{:032x}",
                get_byte_hash("The quick brown fox jumps over the lazy dog".as_bytes()).unwrap()
            )
        );
    }

    #[test]
    fn bytes() {
        assert_eq!(
            "5c96e18ed758dfe5a80dbeca5d4679313e555501f32fe2baf322b5cb435a8a5e",
            format!(
                "{:032x}",
                get_byte_hash(&[
                    0x90, 0xdc, 0xe0, 0x5c, 0xfc, 0x77, 0x26, 0x67, 0x4f, 0x60, 0x61, 0x70, 0xc8,
                    0x6d, 0xfc, 0x9b
                ])
                .unwrap()
            )
        );
    }

    #[test]
    fn nullbyte() {
        assert_eq!(
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            format!("{:032x}", get_byte_hash(&[]).unwrap())
        );
    }
}
