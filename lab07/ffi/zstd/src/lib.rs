use std::ffi::c_void;

use zstd_sys::{self, ZSTD_CONTENTSIZE_ERROR, ZSTD_CONTENTSIZE_UNKNOWN};

#[derive(Debug, thiserror::Error)]
pub enum ZstdError {
  #[error("requested compression level: {0} not supported, \
    max is 22")]
  ExcessiveLevelError(i32),

  #[error("compression failed")]
  CompressionError,

  #[error("decompression failed")]
  DecompressionError,

  #[error("could not parse frame size")]
  FrameParsingError,
}

pub fn compress_buffer(
  src: &[u8],
  dst: &mut [u8],
  level: i32
) -> Result<usize, ZstdError> {
  if level > 22 {
    return Err(ZstdError::ExcessiveLevelError(level));
  }

  let res = unsafe {
    zstd_sys::ZSTD_compress(
      dst.as_mut_ptr().cast::<c_void>(),
      dst.len(),
      src.as_ptr().cast::<c_void>(),
      src.len(),
      level,
    )
  };

  let err = unsafe {
    zstd_sys::ZSTD_isError(res)
  };
  if err != 0 {
    return Err(ZstdError::CompressionError);
  }

  Ok(res)
}

pub fn decompress_buffer(
  src: &[u8],
  dst: &mut [u8],
) -> Result<usize, ZstdError> {
  let res = unsafe {
    zstd_sys::ZSTD_decompress(
      dst.as_mut_ptr().cast::<c_void>(),
      dst.len(),
      src.as_ptr().cast::<c_void>(),
      src.len(),
    )
  };

  let err = unsafe {
    zstd_sys::ZSTD_isError(res)
  };
  if err != 0 {
    return Err(ZstdError::DecompressionError);
  }

  Ok(res)
}

pub fn max_compressed_size(size: usize) -> usize {
  unsafe {
    zstd_sys::ZSTD_compressBound(size)
  }
}

pub fn decompressed_size(src: &[u8]) -> Result<usize, ZstdError> {
  let res = unsafe {
    zstd_sys::ZSTD_getFrameContentSize(
      src.as_ptr().cast::<c_void>(),
      src.len(),
    )
  };
  if res == ZSTD_CONTENTSIZE_UNKNOWN as u64
    || res == ZSTD_CONTENTSIZE_ERROR as u64 {
    return Err(ZstdError::FrameParsingError);
  }

  Ok(usize::try_from(res)
    .map_err(|_| ZstdError::FrameParsingError)?)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn round_trip() {
    let src = b"hello zstd! ".repeat(100);
    let mut compressed = vec![0u8; max_compressed_size(src.len())];

    let c_len = compress_buffer(&src, &mut compressed, 3).unwrap();
    let compressed = &compressed[..c_len];

    assert_eq!(decompressed_size(compressed).unwrap(), src.len());

    let mut out = vec![0u8; src.len()];
    let d_len = decompress_buffer(compressed, &mut out).unwrap();
    assert_eq!(d_len, src.len());
    assert_eq!(out, src);
  }

  #[test]
  fn empty_input() {
    let src: &[u8] = &[];
    let mut compressed = vec![0u8; max_compressed_size(0)];

    let c_len = compress_buffer(src, &mut compressed, 1).unwrap();
    let compressed = &compressed[..c_len];

    assert_eq!(decompressed_size(compressed).unwrap(), 0);

    let mut out = [];
    let d_len = decompress_buffer(compressed, &mut out).unwrap();
    assert_eq!(d_len, 0);
  }

  #[test]
  fn rejects_excessive_level() {
    let mut dst = [0u8; 64];
    let err = compress_buffer(b"test", &mut dst, 23).unwrap_err();
    assert!(matches!(err, ZstdError::ExcessiveLevelError(23)));
  }

  #[test]
  fn dst_buffer_too_small() {
    let src = b"some data that will not fit in 1 byte";
    let mut tiny_dst = [0u8; 1];
    let err = compress_buffer(src, &mut tiny_dst, 1).unwrap_err();
    assert!(matches!(err, ZstdError::CompressionError));
  }

  #[test]
  fn invalid_frame_errors() {
    let garbage = b"not a valid zstd frame";
    assert!(matches!(
      decompressed_size(garbage),
      Err(ZstdError::FrameParsingError)
    ));

    let mut out = [0u8; 64];
    assert!(matches!(
      decompress_buffer(garbage, &mut out),
      Err(ZstdError::DecompressionError)
    ));
  }
}
