use std::io::Read;
use std::fs::File;
use std::path::Path;

use elf_rs::Elf;

pub fn is_valid_elf(content: &[u8]) -> bool {
  match Elf::from_bytes(content) {
    Ok(_) => true,
    Err(_) => false,
  }
}

pub fn is_valid_elf_file<P: AsRef<Path>>(filename: P) -> bool {
  let mut f = File::open(&filename).unwrap();
  let mut buf: Vec<u8> = Vec::new();
  f.read_to_end(&mut buf).unwrap();

  is_valid_elf(&buf)
}

