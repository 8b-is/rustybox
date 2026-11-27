//! `tar` backed by the `tar` crate, composing with flate2/bzip2/xz2 for
//! `-z`/`-j`/`-J`. Common surface: `-c` create, `-x` extract, `-t` list;
//! `-f FILE` (else stdin/stdout), `-C DIR`, `-v` verbose. BusyBox-style bundled
//! or bare option clusters (`tar -czf a.tgz .` and `tar czf a.tgz .`).

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};

const IO_BUF_SIZE: usize = 64 * 1024;

/// Direct fd-1 writer bypassing `StdoutLock`'s `LineWriter` for `-cf -` and `-tf`.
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

#[derive(PartialEq)]
enum Mode {
  Create,
  Extract,
  List,
}

#[derive(Clone, Copy)]
enum Comp {
  None,
  Gz,
  Bz2,
  Xz,
}

pub fn run(argv: &[&str]) -> i32 {
  let mut mode: Option<Mode> = None;
  let mut comp = Comp::None;
  let mut verbose = false;
  let mut file: Option<&str> = None;
  let mut chdir: Option<&str> = None;
  let mut inputs: Vec<&str> = Vec::new();

  let mut want: Option<char> = None; // pending arg for -f / -C
  let mut it = argv.iter().skip(1).copied();
  let mut first = true;
  while let Some(a) = it.next() {
    if let Some(w) = want.take() {
      match w {
        'f' => file = Some(a),
        'C' => chdir = Some(a),
        _ => {}
      }
      continue;
    }
    let is_cluster =
      a.starts_with('-') || (first && !a.is_empty() && a.chars().all(|c| "cxtzjJvftC".contains(c)));
    first = false;
    if is_cluster {
      for c in a.trim_start_matches('-').chars() {
        match c {
          'c' => mode = Some(Mode::Create),
          'x' => mode = Some(Mode::Extract),
          't' => mode = Some(Mode::List),
          'z' => comp = Comp::Gz,
          'j' => comp = Comp::Bz2,
          'J' => comp = Comp::Xz,
          'v' => verbose = true,
          'f' => want = Some('f'),
          'C' => want = Some('C'),
          _ => {}
        }
      }
    } else {
      inputs.push(a);
    }
  }

  let mode = match mode {
    Some(m) => m,
    None => {
      eprintln!("tar: need -c, -x or -t");
      return 2;
    }
  };

  let res = match mode {
    Mode::Create => create(file, chdir, &inputs, comp, verbose),
    Mode::Extract => extract(file, chdir, comp, verbose),
    Mode::List => list(file, comp),
  };
  match res {
    Ok(()) => 0,
    Err(e) => {
      eprintln!("tar: {e}");
      1
    }
  }
}

fn wrap_writer(w: Box<dyn Write>, comp: Comp) -> io::Result<Box<dyn Write>> {
  Ok(match comp {
    Comp::None => w,
    #[cfg(feature = "modern-gzip")]
    Comp::Gz => Box::new(flate2::write::GzEncoder::new(
      w,
      flate2::Compression::new(6),
    )),
    #[cfg(feature = "modern-bzip2")]
    Comp::Bz2 => Box::new(bzip2::write::BzEncoder::new(w, bzip2::Compression::new(9))),
    #[cfg(feature = "modern-xz")]
    Comp::Xz => Box::new(xz2::write::XzEncoder::new(w, 6)),
    #[allow(unreachable_patterns)]
    _ => return Err(unsupported()),
  })
}

fn wrap_reader(r: Box<dyn Read>, comp: Comp) -> io::Result<Box<dyn Read>> {
  Ok(match comp {
    Comp::None => r,
    #[cfg(feature = "modern-gzip")]
    Comp::Gz => Box::new(flate2::read::GzDecoder::new(r)),
    #[cfg(feature = "modern-bzip2")]
    Comp::Bz2 => Box::new(bzip2::read::BzDecoder::new(r)),
    #[cfg(feature = "modern-xz")]
    Comp::Xz => Box::new(xz2::read::XzDecoder::new(r)),
    #[allow(unreachable_patterns)]
    _ => return Err(unsupported()),
  })
}

fn unsupported() -> io::Error {
  io::Error::new(
    io::ErrorKind::Unsupported,
    "compression not built in (enable modern-gzip/bzip2/xz)",
  )
}

fn create(
  file: Option<&str>,
  chdir: Option<&str>,
  inputs: &[&str],
  comp: Comp,
  verbose: bool,
) -> io::Result<()> {
  // Buffer archive writes in 64 KiB chunks instead of raw 512-byte tar blocks.
  let sink: Box<dyn Write> = match file {
    Some(f) if f != "-" => Box::new(BufWriter::with_capacity(IO_BUF_SIZE, File::create(f)?)),
    _ => Box::new(BufWriter::with_capacity(IO_BUF_SIZE, RawStdout)),
  };
  let mut builder = ::tar::Builder::new(wrap_writer(sink, comp)?);
  let base = chdir.unwrap_or(".");
  for input in inputs {
    let path = std::path::Path::new(base).join(input);
    if verbose {
      eprintln!("{input}");
    }
    if path.is_dir() {
      builder.append_dir_all(input, &path)?;
    } else {
      builder.append_path_with_name(&path, input)?;
    }
  }
  builder.into_inner()?.flush()?;
  Ok(())
}

fn extract(file: Option<&str>, chdir: Option<&str>, comp: Comp, verbose: bool) -> io::Result<()> {
  let src: Box<dyn Read> = match file {
    Some(f) if f != "-" => Box::new(BufReader::with_capacity(IO_BUF_SIZE, File::open(f)?)),
    _ => Box::new(BufReader::with_capacity(IO_BUF_SIZE, io::stdin())),
  };
  let mut ar = ::tar::Archive::new(wrap_reader(src, comp)?);
  let dest = chdir.unwrap_or(".");
  for entry in ar.entries()? {
    let mut entry = entry?;
    if verbose {
      eprintln!("{}", entry.path()?.display());
    }
    entry.unpack_in(dest)?;
  }
  Ok(())
}

fn list(file: Option<&str>, comp: Comp) -> io::Result<()> {
  let src: Box<dyn Read> = match file {
    Some(f) if f != "-" => Box::new(BufReader::with_capacity(IO_BUF_SIZE, File::open(f)?)),
    _ => Box::new(BufReader::with_capacity(IO_BUF_SIZE, io::stdin())),
  };
  let mut ar = ::tar::Archive::new(wrap_reader(src, comp)?);
  let mut out = BufWriter::with_capacity(IO_BUF_SIZE, RawStdout);
  for entry in ar.entries()? {
    let entry = entry?;
    writeln!(out, "{}", entry.path()?.display())?;
  }
  out.flush()?;
  Ok(())
}
