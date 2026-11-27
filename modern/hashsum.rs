//! `md5sum`/`sha1sum`/`sha256sum`/`sha512sum`/`sha3sum` on RustCrypto's
//! `md-5`/`sha1`/`sha2`/`sha3` crates (digest 0.11+, with runtime ARMv8 SHA2
//! and x86 SHA-NI hardware acceleration).
//!
//! Covers the full CLI surface: plain hashing of files or stdin (`-`),
//! `-c` check mode against a checksum file (accepting both `HASH  filename`
//! and `HASH *filename` separators), `-s` (status-only) and `-w` (warn on
//! malformed lines), `-b`/`-t` (GNU no-ops), and sha3sum's `-a WIDTH`
//! (224/256/384/512 per FIPS 202).

use std::fs::File;
use std::io::{self, BufWriter, Read, Write};

use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use sha3::{Sha3_224, Sha3_256, Sha3_384, Sha3_512};

const READ_BUF_SIZE: usize = 128 * 1024;
const OUT_BUF_SIZE: usize = 64 * 1024;
const HEX_LUT: &[u8; 16] = b"0123456789abcdef";

/// Direct fd-1 writer bypassing `StdoutLock`'s `LineWriter` for bulk checksum output.
struct RawStdout;

impl Write for RawStdout {
  #[inline]
  fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
    #[cfg(unix)]
    {
      loop {
        let n = unsafe { libc::write(libc::STDOUT_FILENO, buf.as_ptr().cast(), buf.len()) };
        if n >= 0 {
          return Ok(n as usize);
        }
        let err = io::Error::last_os_error();
        if err.kind() == io::ErrorKind::Interrupted {
          continue;
        }
        return Err(err);
      }
    }
    #[cfg(not(unix))]
    {
      io::stdout().write(buf)
    }
  }

  #[inline]
  fn flush(&mut self) -> io::Result<()> {
    Ok(())
  }
}

enum Algo {
  Md5,
  Sha1,
  Sha256,
  Sha512,
  Sha3(u32),
}

/// Zero-allocation lowercase hex encoding into a caller-provided stack buffer.
#[inline]
fn hex_encode_into(bytes: &[u8], out: &mut [u8; 128]) -> usize {
  let mut i = 0;
  for &b in bytes {
    out[i] = HEX_LUT[(b >> 4) as usize];
    out[i + 1] = HEX_LUT[(b & 0x0f) as usize];
    i += 2;
  }
  i
}

fn hash_reader(
  algo: &Algo,
  mut r: impl Read,
  buf: &mut [u8],
  hex_out: &mut [u8; 128],
) -> io::Result<usize> {
  macro_rules! digest_loop {
    ($hasher:expr) => {{
      let mut h = $hasher;
      loop {
        match r.read(buf) {
          Ok(0) => break,
          Ok(n) => h.update(&buf[..n]),
          Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
          Err(e) => return Err(e),
        }
      }
      hex_encode_into(&h.finalize(), hex_out)
    }};
  }
  Ok(match algo {
    Algo::Md5 => digest_loop!(Md5::new()),
    Algo::Sha1 => digest_loop!(Sha1::new()),
    Algo::Sha256 => digest_loop!(Sha256::new()),
    Algo::Sha512 => digest_loop!(Sha512::new()),
    Algo::Sha3(224) => digest_loop!(Sha3_224::new()),
    Algo::Sha3(256) => digest_loop!(Sha3_256::new()),
    Algo::Sha3(384) => digest_loop!(Sha3_384::new()),
    Algo::Sha3(512) => digest_loop!(Sha3_512::new()),
    Algo::Sha3(_) => unreachable!("validated in arg parsing"),
  })
}

fn hash_path(
  algo: &Algo,
  path: &str,
  buf: &mut [u8],
  hex_out: &mut [u8; 128],
) -> io::Result<usize> {
  if path == "-" {
    hash_reader(algo, io::stdin().lock(), buf, hex_out)
  } else {
    hash_reader(algo, File::open(path)?, buf, hex_out)
  }
}

struct Opts {
  check: bool,
  status: bool,
  warn: bool,
  width: u32,
}

fn set_width(o: &mut Opts, v: &str) -> Result<(), String> {
  o.width = v.parse().map_err(|_| format!("sha3sum: bad -a{v}"))?;
  if !matches!(o.width, 224 | 256 | 384 | 512) {
    return Err(format!(
      "sha3sum: bad -a{}: must be 224, 256, 384, or 512",
      o.width
    ));
  }
  Ok(())
}

fn parse_args<'a>(algo_is_sha3: bool, argv: &[&'a str]) -> Result<(Opts, Vec<&'a str>), String> {
  let mut o = Opts {
    check: false,
    status: false,
    warn: false,
    width: 224,
  };
  let mut files = Vec::new();
  let mut it = argv.iter().skip(1).copied();
  while let Some(arg) = it.next() {
    match arg {
      "-c" | "--check" => o.check = true,
      "-s" | "--status" => o.status = true,
      "-w" | "--warn" => o.warn = true,
      "-b" | "--binary" | "-t" | "--text" => {} // GNU compat no-ops
      "-a" if algo_is_sha3 => {
        let v = it.next().ok_or("sha3sum: -a requires a width")?;
        set_width(&mut o, v)?;
      }
      _ if algo_is_sha3 && arg.starts_with("-a") && arg.len() > 2 => {
        set_width(&mut o, &arg[2..])?;
      }
      _ if arg.starts_with('-') && arg.len() > 1 => {
        return Err(format!("{arg}: unrecognized option"));
      }
      _ => files.push(arg),
    }
  }
  if files.is_empty() {
    files.push("-");
  }
  Ok((o, files))
}

fn print_hashes(algo: &Algo, files: &[&str]) -> i32 {
  let mut status = 0;
  let mut buf = vec![0u8; READ_BUF_SIZE];
  let mut hex_out = [0u8; 128];
  let mut out = BufWriter::with_capacity(OUT_BUF_SIZE, RawStdout);

  for path in files {
    match hash_path(algo, path, &mut buf, &mut hex_out) {
      Ok(hex_len) => {
        let _ = out.write_all(&hex_out[..hex_len]);
        let _ = out.write_all(b"  ");
        let _ = out.write_all(path.as_bytes());
        let _ = out.write_all(b"\n");
      }
      Err(e) => {
        let _ = out.flush();
        eprintln!("{path}: {e}");
        status = 1;
      }
    }
  }
  let _ = out.flush();
  status
}

fn check_files(algo: &Algo, prog: &str, files: &[&str], o: &Opts) -> i32 {
  let mut status = 0;
  let mut buf = vec![0u8; READ_BUF_SIZE];
  let mut hex_out = [0u8; 128];
  let mut out = BufWriter::with_capacity(OUT_BUF_SIZE, RawStdout);

  for list_path in files {
    let content = if *list_path == "-" {
      let mut s = String::new();
      if let Err(e) = io::stdin().read_to_string(&mut s) {
        eprintln!("{prog}: {list_path}: {e}");
        status = 1;
        continue;
      }
      s
    } else {
      match std::fs::read_to_string(list_path) {
        Ok(s) => s,
        Err(e) => {
          eprintln!("{prog}: {list_path}: {e}");
          status = 1;
          continue;
        }
      }
    };

    let mut total = 0;
    let mut failed = 0;
    for line in content.lines() {
      let split = line.find("  ").or_else(|| line.find(" *"));
      let Some(idx) = split else {
        if o.warn {
          eprintln!("{prog}: invalid format");
        }
        failed += 1;
        status = 1;
        continue;
      };
      total += 1;
      let expected = line[..idx].as_bytes();
      let filename = &line[idx + 2..];
      let ok = match hash_path(algo, filename, &mut buf, &mut hex_out) {
        Ok(hex_len) => hex_out[..hex_len].eq_ignore_ascii_case(expected),
        Err(_) => false,
      };
      if ok {
        if !o.status {
          let _ = out.write_all(filename.as_bytes());
          let _ = out.write_all(b": OK\n");
        }
      } else {
        if !o.status {
          let _ = out.write_all(filename.as_bytes());
          let _ = out.write_all(b": FAILED\n");
        }
        failed += 1;
        status = 1;
      }
    }

    let _ = out.flush();
    if failed != 0 && !o.status {
      eprintln!("{prog}: WARNING: {failed} of {total} computed checksums did NOT match");
    }
    if total == 0 {
      status = 1;
      eprintln!("{prog}: {list_path}: no checksum lines found");
    }
  }
  let _ = out.flush();
  status
}

pub fn run(name: &str, argv: &[&str]) -> i32 {
  let algo_is_sha3 = name == "sha3sum";
  let (opts, files) = match parse_args(algo_is_sha3, argv) {
    Ok(v) => v,
    Err(e) => {
      eprintln!("{e}");
      return 1;
    }
  };
  let algo = match name {
    "md5sum" => Algo::Md5,
    "sha1sum" => Algo::Sha1,
    "sha256sum" => Algo::Sha256,
    "sha512sum" => Algo::Sha512,
    "sha3sum" => Algo::Sha3(opts.width),
    _ => unreachable!("only registered for the five hashsum applet names"),
  };

  if opts.check {
    check_files(&algo, name, &files, &opts)
  } else {
    print_hashes(&algo, &files)
  }
}

#[allow(dead_code)]
pub fn run_and_exit(argv: &[&str]) -> ! {
  let name = std::path::Path::new(argv.first().copied().unwrap_or(""))
    .file_name()
    .and_then(|s| s.to_str())
    .unwrap_or("md5sum");
  std::process::exit(run(name, argv));
}
