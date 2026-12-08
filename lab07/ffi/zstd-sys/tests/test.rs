use std::ffi::c_void;

use zstd_sys;

#[test]
fn compression_test() {
  let mut src_buff = [0u8; 1024];
  rand::fill(&mut src_buff[..]);

  let mut out_buff = [0u8; 1024];

  unsafe {
    let max_size = zstd_sys::ZSTD_compressBound(src_buff.len());
    let mut cmp_buff: Vec<u8> = Vec::with_capacity(max_size);

    let compressed_size = zstd_sys::ZSTD_compress(
      cmp_buff.as_mut_ptr().cast::<c_void>(),
      cmp_buff.capacity(),
      src_buff.as_ptr().cast::<c_void>(),
      src_buff.len(),
      1,
    );
    assert_eq!(zstd_sys::ZSTD_isError(compressed_size), 0);
    assert!(compressed_size <= max_size);
    cmp_buff.set_len(compressed_size);

    let content_size = zstd_sys::ZSTD_getFrameContentSize(
      cmp_buff.as_ptr().cast::<c_void>(),
      cmp_buff.len(),
    );

    let decompressed_size = zstd_sys::ZSTD_decompress(
      out_buff.as_mut_ptr().cast::<c_void>(),
      out_buff.len(),
      cmp_buff.as_ptr().cast::<c_void>(),
      compressed_size,
    );
    assert_eq!(zstd_sys::ZSTD_isError(decompressed_size), 0);
    assert_eq!(decompressed_size, src_buff.len());
    assert_eq!(content_size as usize, decompressed_size);
  }

  assert_eq!(src_buff, out_buff);
}
