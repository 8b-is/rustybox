//! `grep`/`egrep`/`fgrep` backed by ripgrep's library crates
//! (`grep-regex` + `grep-searcher`), with recursion via `ignore`.
//!
//! Covers the common BusyBox/POSIX grep surface: `-i -v -n -c -l -q -F -w -r/-R
//! -h -H -s -e`, patterns from args or `-e`, files or stdin. Exit status
//! follows grep convention: 0 = match found, 1 = no match, 2 = error.

use std::io::{self, BufWriter, Write};
use std::path::Path;

use grep_regex::RegexMatcherBuilder;
use grep_searcher::{MmapChoice, Searcher, SearcherBuilder, Sink, SinkMatch};

const OUT_BUF_CAP: usize = 64 * 1024;

/// Direct fd-1 writer bypassing `std::io::StdoutLock`'s internal `LineWriter`,
/// which otherwise splits every buffered flush on `\n` into one `write(1)`
/// syscall per matching line.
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

#[derive(Default)]
struct Opts<'a> {
  ignore_case: bool,
  invert: bool,
  count: bool,
  line_number: bool,
  files_with_matches: bool,
  quiet: bool,
  fixed: bool,
  word: bool,
  recursive: bool,
  no_filename: bool,
  with_filename: bool,
  no_messages: bool,
  patterns: Vec<String>,
  files: Vec<&'a str>,
}

pub fn run(name: &str, argv: &[&str]) -> i32 {
  let prog = name.rsplit('/').next().unwrap_or(name);
  let mut o = Opts::default();
  o.fixed = prog == "fgrep";

  let mut args = argv.iter().skip(1).copied();
  let mut pattern_from_flag = false;
  let mut only_files = false; // after "--"
  while let Some(arg) = args.next() {
    if !only_files && arg == "--" {
      only_files = true;
      continue;
    }
    if !only_files && arg.starts_with('-') && arg.len() > 1 {
      if let Some(rest) = arg.strip_prefix("--") {
        match rest {
          "ignore-case" => o.ignore_case = true,
          "invert-match" => o.invert = true,
          "count" => o.count = true,
          "line-number" => o.line_number = true,
          "files-with-matches" => o.files_with_matches = true,
          "quiet" | "silent" => o.quiet = true,
          "fixed-strings" => o.fixed = true,
          "word-regexp" => o.word = true,
          "recursive" => o.recursive = true,
          "no-filename" => o.no_filename = true,
          "with-filename" => o.with_filename = true,
          "no-messages" => o.no_messages = true,
          "version" => {
            println!("grep (rustybox, ripgrep engine)");
            return 0;
          }
          "help" => {
            println!("usage: grep [-ivnclqFwrHhs] [-e PATTERN] PATTERN [FILE...]");
            return 0;
          }
          "regexp" => {
            if let Some(p) = args.next() {
              o.patterns.push(p.to_string());
              pattern_from_flag = true;
            }
          }
          _ => {}
        }
        continue;
      }
      // bundled short flags, e.g. -in, -e PATTERN
      let mut chars = arg[1..].chars();
      while let Some(c) = chars.next() {
        match c {
          'i' => o.ignore_case = true,
          'v' => o.invert = true,
          'c' => o.count = true,
          'n' => o.line_number = true,
          'l' => o.files_with_matches = true,
          'q' => o.quiet = true,
          'F' => o.fixed = true,
          'w' => o.word = true,
          'r' | 'R' => o.recursive = true,
          'h' => o.no_filename = true,
          'H' => o.with_filename = true,
          's' => o.no_messages = true,
          'e' => {
            let rem = chars.as_str();
            let p = if rem.is_empty() {
              args.next().map(str::to_string)
            } else {
              Some(rem.to_string())
            };
            if let Some(p) = p {
              o.patterns.push(p);
              pattern_from_flag = true;
            }
            break;
          }
          _ => {}
        }
      }
      continue;
    }
    // positional: first is the pattern (unless -e was used), rest are files
    if o.patterns.is_empty() && !pattern_from_flag {
      o.patterns.push(arg.to_string());
    } else {
      o.files.push(arg);
    }
  }

  if o.patterns.is_empty() {
    eprintln!("{}: no pattern", prog);
    return 2;
  }

  let mut builder = RegexMatcherBuilder::new();
  builder
    .case_insensitive(o.ignore_case)
    .word(o.word)
    .fixed_strings(o.fixed);
  let matcher = match builder.build_many(&o.patterns) {
    Ok(m) => m,
    Err(e) => {
      if !o.no_messages {
        eprintln!("{}: {}", prog, e);
      }
      return 2;
    }
  };

  // SAFETY: `MmapChoice::auto()` follows ripgrep's standard heuristic to mmap
  // regular files, avoiding kernel-to-user read() buffer copies on large scans.
  let mut searcher = SearcherBuilder::new()
    .line_number(o.line_number)
    .invert_match(o.invert)
    .memory_map(unsafe { MmapChoice::auto() })
    .build();

  let show_filename = !o.no_filename && (o.with_filename || o.recursive || o.files.len() > 1);

  let mut any_match = false;
  let mut had_error = false;
  let mut out = BufWriter::with_capacity(OUT_BUF_CAP, RawStdout);

  let mut search_one = |path_opt: Option<&Path>, label: Option<&[u8]>| -> bool {
    let mut sink = GrepSink {
      wtr: &mut out,
      path: if show_filename { label } else { None },
      line_number: o.line_number,
      count_only: o.count,
      files_with_matches: o.files_with_matches,
      quiet: o.quiet,
      count: 0,
      matched: false,
    };
    let res = match path_opt {
      None => searcher.search_reader(&matcher, io::stdin().lock(), &mut sink),
      Some(p) => searcher.search_path(&matcher, p, &mut sink),
    };
    let matched = sink.matched;
    let count = sink.count;
    if let Err(e) = res {
      if e.kind() == io::ErrorKind::BrokenPipe {
        return true;
      }
      if !o.no_messages {
        let where_ = path_opt
          .map(|p| p.to_string_lossy())
          .unwrap_or_else(|| "(standard input)".into());
        eprintln!("{}: {}: {}", prog, where_, e);
      }
      had_error = true;
      return false;
    }
    if matched {
      any_match = true;
    }
    if o.quiet && any_match {
      return true;
    }
    if o.count {
      if show_filename {
        if let Some(p) = label {
          let _ = out.write_all(p);
          let _ = out.write_all(b":");
        }
      }
      let mut num_buf = [0u8; 24];
      let s = fmt_u64(count, &mut num_buf);
      let _ = out.write_all(s);
      let _ = out.write_all(b"\n");
    } else if o.files_with_matches && matched {
      if let Some(p) = label {
        let _ = out.write_all(p);
        let _ = out.write_all(b"\n");
      }
    }
    false
  };

  if o.files.is_empty() {
    if o.recursive {
      for entry in ignore::WalkBuilder::new(".")
        .standard_filters(false)
        .build()
      {
        if let Ok(e) = entry {
          if e.file_type().map(|t| t.is_file()).unwrap_or(false) {
            let p = e.path();
            #[cfg(unix)]
            let label = std::os::unix::ffi::OsStrExt::as_bytes(p.as_os_str());
            #[cfg(not(unix))]
            let label_owned = p.to_string_lossy();
            #[cfg(not(unix))]
            let label = label_owned.as_bytes();
            if search_one(Some(p), Some(label)) {
              let _ = out.flush();
              return if any_match { 0 } else { 1 };
            }
          }
        }
      }
    } else if search_one(None, None) {
      let _ = out.flush();
      return if any_match { 0 } else { 1 };
    }
  } else {
    for f in &o.files {
      let p = Path::new(f);
      if o.recursive && p.is_dir() {
        for entry in ignore::WalkBuilder::new(p)
          .standard_filters(false)
          .build()
        {
          if let Ok(e) = entry {
            if e.file_type().map(|t| t.is_file()).unwrap_or(false) {
              let ep = e.path();
              #[cfg(unix)]
              let label = std::os::unix::ffi::OsStrExt::as_bytes(ep.as_os_str());
              #[cfg(not(unix))]
              let label_owned = ep.to_string_lossy();
              #[cfg(not(unix))]
              let label = label_owned.as_bytes();
              if search_one(Some(ep), Some(label)) {
                let _ = out.flush();
                return if any_match { 0 } else { 1 };
              }
            }
          }
        }
      } else if search_one(Some(p), Some(f.as_bytes())) {
        let _ = out.flush();
        return if any_match { 0 } else { 1 };
      }
    }
  }

  let _ = out.flush();

  if had_error {
    2
  } else if any_match {
    0
  } else {
    1
  }
}

/// Fast zero-alloc unsigned integer formatting into a stack buffer.
#[inline]
fn fmt_u64(mut n: u64, buf: &mut [u8; 24]) -> &[u8] {
  let mut i = buf.len();
  if n == 0 {
    i -= 1;
    buf[i] = b'0';
    return &buf[i..];
  }
  while n > 0 {
    i -= 1;
    buf[i] = b'0' + (n % 10) as u8;
    n /= 10;
  }
  &buf[i..]
}

struct GrepSink<'a, W: Write> {
  wtr: &'a mut W,
  path: Option<&'a [u8]>,
  line_number: bool,
  count_only: bool,
  files_with_matches: bool,
  quiet: bool,
  count: u64,
  matched: bool,
}

impl<'a, W: Write> Sink for GrepSink<'a, W> {
  type Error = io::Error;

  #[inline]
  fn matched(&mut self, _searcher: &Searcher, mat: &SinkMatch) -> Result<bool, io::Error> {
    self.matched = true;
    self.count += 1;
    if self.quiet || self.files_with_matches {
      return Ok(false); // seen a match; nothing more to do for this source
    }
    if self.count_only {
      return Ok(true); // keep counting, don't print lines
    }
    if let Some(p) = self.path {
      self.wtr.write_all(p)?;
      self.wtr.write_all(b":")?;
    }
    if self.line_number {
      if let Some(n) = mat.line_number() {
        let mut num_buf = [0u8; 24];
        let s = fmt_u64(n, &mut num_buf);
        self.wtr.write_all(s)?;
        self.wtr.write_all(b":")?;
      }
    }
    self.wtr.write_all(mat.bytes())?;
    Ok(true)
  }
}
