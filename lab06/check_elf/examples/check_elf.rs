use std::process::exit;

use check_elf::is_valid_elf_file;

fn main() {
  let filename = std::env::args().nth(1).unwrap();
  if is_valid_elf_file(&filename) {
    println!("{filename} is a valid ELF file");
    exit(0);
  } else {
    println!("{filename} is NOT a valid ELF file");
    exit(1);
  }
}
