//! Generic (de)compressor for the gzip / bzip2 / xz applet families, sharing
//! one CLI implementation across codecs.
//!
//! Each family is a [`Codec`] (its applet names, suffix, encode/decode fns).
//! Common surface: compress/decompress files or stdin↔stdout, `-c` (stdout),
//! `-d` (decompress), `-k` (keep input), `-f` (force), `-1..-9` (level). Applet
//! name sets the default mode: `un*`/`*cat` decompress, `*cat` implies `-c`.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;

const IO_BUF_SIZE: usize = 64 * 1024;

/// Direct fd-1 writer bypassing `StdoutLock`'s `LineWriter`, which would
/// otherwise scan binary compressed streams for `0x0a` bytes and flush every
/// few hundred bytes.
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

pub struct Codec {
  pub comp: &'static str,   // e.g. "gzip"
  pub decomp: &'static str, // e.g. "gunzip"
  pub cat: &'static str,    // e.g. "zcat"
  pub suffix: &'static str, // e.g. ".gz"
  pub encode: fn(&mut dyn Read, &mut dyn Write, u32) -> io::Result<()>,
  pub decode: fn(&mut dyn Read, &mut dyn Write) -> io::Result<()>,
}

/// 64 KiB buffered copy loop (avoids `io::copy`'s 8 KiB stack buffer over
/// `dyn Read` / `dyn Write`, reducing virtual dispatch and syscall overhead).
fn copy_64k(src: &mut dyn Read, dst: &mut dyn Write) -> io::Result<()> {
  let mut buf = vec![0u8; IO_BUF_SIZE];
  loop {
    let n = match src.read(&mut buf) {
      Ok(0) => return Ok(()),
      Ok(n) => n,
      Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
      Err(e) => return Err(e),
    };
    dst.write_all(&buf[..n])?;
  }
}

pub fn run(name: &str, argv: &[&str], c: &Codec) -> i32 {
  let prog = name.rsplit('/').next().unwrap_or(name);
  let mut decompress = prog == c.decomp || prog == c.cat;
  let mut to_stdout = prog == c.cat;
  let mut keep = false;
  let mut force = false;
  let mut level = 6u32;
  let mut files: Vec<&str> = Vec::new();

  for a in argv.iter().skip(1).copied() {
    if a.len() > 1 && a.starts_with('-') && a != "-" {
      if let Some(long) = a.strip_prefix("--") {
        match long {
          "decompress" | "uncompress" => decompress = true,
          "stdout" | "to-stdout" => to_stdout = true,
          "keep" => keep = true,
          "force" => force = true,
          "version" => {
            println!("{} (rustybox)", c.comp);
            return 0;
          }
          _ => {}
        }
        continue;
      }
      for ch in a[1..].chars() {
        match ch {
          'd' => decompress = true,
          'c' => to_stdout = true,
          'k' => keep = true,
          'f' => force = true,
          '1'..='9' => level = ch.to_digit(10).unwrap(),
          _ => {} // -n -q -v -N -T... accepted, no-op
        }
      }
      continue;
    }
    files.push(a);
  }

  if files.is_empty() {
    let r = io::stdin();
    let mut rd = BufReader::with_capacity(IO_BUF_SIZE, r.lock());
    let mut wr = BufWriter::with_capacity(IO_BUF_SIZE, RawStdout);
    let res = if decompress {
      (c.decode)(&mut rd, &mut wr)
    } else {
      (c.encode)(&mut rd, &mut wr, level)
    }
    .and_then(|()| wr.flush());
    return report(c.comp, "(stdin)", res);
  }

  let mut rc = 0;
  for f in &files {
    if report(
      c.comp,
      f,
      process(f, decompress, to_stdout, keep, force, level, c),
    ) != 0
    {
      rc = 1;
    }
  }
  rc
}

fn process(
  f: &str,
  decompress: bool,
  to_stdout: bool,
  keep: bool,
  force: bool,
  level: u32,
  c: &Codec,
) -> io::Result<()> {
  let mut input = BufReader::with_capacity(IO_BUF_SIZE, File::open(f)?);
  if decompress {
    if to_stdout {
      let mut w = BufWriter::with_capacity(IO_BUF_SIZE, RawStdout);
      (c.decode)(&mut input, &mut w)?;
      w.flush()?;
    } else {
      let out = f
        .strip_suffix(c.suffix)
        .ok_or_else(|| err(&format!("{f}: unknown suffix -- ignored")))?;
      guard(out, force)?;
      let mut w = BufWriter::with_capacity(IO_BUF_SIZE, File::create(out)?);
      (c.decode)(&mut input, &mut w)?;
      w.flush()?;
      if !keep {
        std::fs::remove_file(f)?;
      }
    }
  } else if to_stdout {
    let mut w = BufWriter::with_capacity(IO_BUF_SIZE, RawStdout);
    (c.encode)(&mut input, &mut w, level)?;
    w.flush()?;
  } else {
    let out = format!("{f}{}", c.suffix);
    guard(&out, force)?;
    let mut w = BufWriter::with_capacity(IO_BUF_SIZE, File::create(&out)?);
    (c.encode)(&mut input, &mut w, level)?;
    w.flush()?;
    if !keep {
      std::fs::remove_file(f)?;
    }
  }
  Ok(())
}

fn guard(path: &str, force: bool) -> io::Result<()> {
  if !force && Path::new(path).exists() {
    return Err(err(&format!("{path} already exists (use -f to overwrite)")));
  }
  Ok(())
}

fn err(m: &str) -> io::Error {
  io::Error::new(io::ErrorKind::Other, m.to_string())
}

fn report(prog: &str, what: &str, res: io::Result<()>) -> i32 {
  match res {
    Ok(()) => 0,
    Err(e) => {
      eprintln!("{prog}: {what}: {e}");
      1
    }
  }
}

// ---- codecs -------------------------------------------------------------

#[cfg(feature = "modern-gzip")]
pub const GZIP: Codec = Codec {
  comp: "gzip",
  decomp: "gunzip",
  cat: "zcat",
  suffix: ".gz",
  encode: gz_enc,
  decode: gz_dec,
};
#[cfg(feature = "modern-gzip")]
fn gz_enc(src: &mut dyn Read, dst: &mut dyn Write, level: u32) -> io::Result<()> {
  let mut e = flate2::write::GzEncoder::new(dst, flate2::Compression::new(level));
  copy_64k(src, &mut e)?;
  e.finish()?;
  Ok(())
}
#[cfg(feature = "modern-gzip")]
fn gz_dec(src: &mut dyn Read, dst: &mut dyn Write) -> io::Result<()> {
  let mut d = flate2::read::GzDecoder::new(src);
  copy_64k(&mut d, dst)
}

#[cfg(feature = "modern-bzip2")]
pub const BZIP2: Codec = Codec {
  comp: "bzip2",
  decomp: "bunzip2",
  cat: "bzcat",
  suffix: ".bz2",
  encode: bz_enc,
  decode: bz_dec,
};
#[cfg(feature = "modern-bzip2")]
fn bz_enc(src: &mut dyn Read, dst: &mut dyn Write, level: u32) -> io::Result<()> {
  let lvl = bzip2::Compression::new(level.clamp(1, 9));
  let mut e = bzip2::write::BzEncoder::new(dst, lvl);
  copy_64k(src, &mut e)?;
  e.finish()?;
  Ok(())
}
#[cfg(feature = "modern-bzip2")]
fn bz_dec(src: &mut dyn Read, dst: &mut dyn Write) -> io::Result<()> {
  let mut d = bzip2::read::BzDecoder::new(src);
  copy_64k(&mut d, dst)
}

#[cfg(feature = "modern-xz")]
pub const XZ: Codec = Codec {
  comp: "xz",
  decomp: "unxz",
  cat: "xzcat",
  suffix: ".xz",
  encode: xz_enc,
  decode: xz_dec,
};
#[cfg(feature = "modern-xz")]
fn xz_enc(src: &mut dyn Read, dst: &mut dyn Write, level: u32) -> io::Result<()> {
  let mut e = xz2::write::XzEncoder::new(dst, level.clamp(0, 9));
  copy_64k(src, &mut e)?;
  e.finish()?;
  Ok(())
}
#[cfg(feature = "modern-xz")]
fn xz_dec(src: &mut dyn Read, dst: &mut dyn Write) -> io::Result<()> {
  let mut d = xz2::read::XzDecoder::new(src);
  copy_64k(&mut d, dst)
}
