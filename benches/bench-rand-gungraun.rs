use gungraun::prelude::*;
use gungraun::{Callgrind, FlamegraphConfig};
use sha2_rs::get_sha256_hash;
use std::hint::black_box;
use std::io::{BufReader, Write};
use tempfile::NamedTempFile;

fn get_random_file(size: usize) -> NamedTempFile {
    let mut tempfile = NamedTempFile::new_in("/var/tmp").unwrap();
    let random = &mut vec![0_u8; size];
    getrandom::fill(random).unwrap();
    let _ = tempfile.write(random).unwrap();
    tempfile.flush().unwrap();
    let path_string = &tempfile.path().display().to_string();
    println!("Path: {}, size: {}", path_string, FileSize::new(size));
    tempfile
}

#[library_benchmark]
#[bench::v_short(args = (128<<1), setup = get_random_file)] // 128 B
#[bench::short(args = (4<<10), setup = get_random_file)] // 4 KiB
#[bench::medium(args = (512<<10), setup = get_random_file)] // 512 KiB
#[bench::long(args = (4<<20), setup = get_random_file)] // 4 MiB
#[bench::v_long(args = (128<<20), setup = get_random_file)] // 128 MiB
fn rand_benches(file: NamedTempFile) {
    let mut reader = BufReader::new(file.reopen().unwrap());
    black_box(get_sha256_hash(&mut reader));
}

struct FileSize {
    size: usize,
}

impl std::fmt::Display for FileSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let format_string = match self {
            Self { size: ..1024 } => format!("{} B", self.size),
            Self { size: ..1048576 } => format!("{} KiB", self.size >> 10),
            Self { size: ..1073741824 } => format!("{} MiB", self.size >> 20),
            _ => format!("{} GiB", self.size >> 30),
        };
        write!(f, "{}", format_string)
    }
}

impl FileSize {
    fn new(size: usize) -> Self {
        Self { size }
    }
}

library_benchmark_group!(name = rand_benches_group, benchmarks = rand_benches);

main!(
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().flamegraph(FlamegraphConfig::default())),
    library_benchmark_groups = rand_benches_group
);
