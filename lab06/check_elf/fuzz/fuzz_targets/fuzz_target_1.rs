#![no_main]

use check_elf::is_valid_elf;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
  let _ = is_valid_elf(data);
});
