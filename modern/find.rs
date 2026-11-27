//! `find` backed by `walkdir` (traversal) + `globset` (glob matching).
//!
//! Common BusyBox/POSIX surface: starting paths; predicates `-name -iname
//! -path -ipath -type -maxdepth -mindepth -empty -not/!`; actions `-print
//! -print0 -delete -exec ... {} ;` and `-exec ... {} +`. Predicates are ANDed
//! (implicit `-a`); `-o` / grouping are not supported (rare in practice).

use std::io::{self, BufWriter, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::process::Command;
use std::time::SystemTime;

use globset::GlobBuilder;
use walkdir::WalkDir;

const OUT_BUF_CAP: usize = 64 * 1024;

/// Direct fd-1 writer bypassing `StdoutLock`'s `LineWriter` so `-print` emits
/// full 64 KiB batches instead of one `write(1)` syscall per matched path.
struct RawStdout;

impl Write for RawStdout {
  #[inline]
  fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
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

  #[inline]
  fn flush(&mut self) -> io::Result<()> {
    Ok(())
  }
}

fn parse_num_cmp(s: &str) -> Option<(i64, char)> {
  if let Some(rest) = s.strip_prefix('+') {
    rest.parse().ok().map(|n| (n, '+'))
  } else if let Some(rest) = s.strip_prefix('-') {
    rest.parse().ok().map(|n| (n, '-'))
  } else {
    s.parse().ok().map(|n| (n, '='))
  }
}

fn parse_size(s: &str) -> Option<(u64, char)> {
  let (cmp, rest) = if let Some(r) = s.strip_prefix('+') {
    ('+', r)
  } else if let Some(r) = s.strip_prefix('-') {
    ('-', r)
  } else {
    ('=', s)
  };

  let digit_end = rest
    .bytes()
    .position(|b| !b.is_ascii_digit())
    .unwrap_or(rest.len());
  if digit_end == 0 {
    return None;
  }
  let n: u64 = rest[..digit_end].parse().ok()?;
  let mult = if digit_end == rest.len() {
    // POSIX / BusyBox default without suffix is 512-byte blocks.
    512
  } else {
    match rest[digit_end..].chars().next()? {
      'c' => 1,
      'b' | 'w' => 512,
      'k' => 1024,
      'M' => 1024 * 1024,
      'G' => 1024 * 1024 * 1024,
      _ => return None,
    }
  };
  Some((n * mult, cmp))
}

fn parse_uid(s: &str) -> Option<u32> {
  if let Ok(uid) = s.parse::<u32>() {
    return Some(uid);
  }
  use std::ffi::CString;
  let cstr = CString::new(s).ok()?;
  unsafe {
    let pw = libc::getpwnam(cstr.as_ptr());
    if !pw.is_null() {
      return Some((*pw).pw_uid);
    }
  }
  None
}

fn parse_gid(s: &str) -> Option<u32> {
  if let Ok(gid) = s.parse::<u32>() {
    return Some(gid);
  }
  use std::ffi::CString;
  let cstr = CString::new(s).ok()?;
  unsafe {
    let gr = libc::getgrnam(cstr.as_ptr());
    if !gr.is_null() {
      return Some((*gr).gr_gid);
    }
  }
  None
}

fn parse_perm(s: &str) -> Option<(u32, char)> {
  let (cmp, rest) = if let Some(r) = s.strip_prefix('-') {
    ('-', r)
  } else if let Some(r) = s.strip_prefix('/') {
    ('/', r)
  } else if let Some(r) = s.strip_prefix('+') {
    ('+', r)
  } else {
    ('=', s)
  };
  u32::from_str_radix(rest, 8).ok().map(|n| (n, cmp))
}

enum Pred {
  Name(globset::GlobMatcher),
  Path(globset::GlobMatcher),
  Type(char),
  Empty,
  Not(Box<Pred>),
  Mtime(i64, char),
  Mmin(i64, char),
  Newer(SystemTime),
  Size(u64, char),
  Inum(u64),
  Links(u64, char),
  Perm(u32, char),
  Executable,
  User(u32),
  Group(u32),
  Prune,
}

enum Action<'a> {
  Print,
  Print0,
  Delete,
  Exec { argv: Vec<&'a str>, batch: bool },
  Quit,
}

#[allow(dead_code)]
pub fn run_and_exit(argv: &[&str]) -> ! {
  let rc = run(argv);
  std::process::exit(rc);
}

pub fn run(argv: &[&str]) -> i32 {
  let mut args = argv.iter().skip(1).copied().peekable();

  // Leading operands are starting paths (until the first token that looks like
  // an expression: starts with '-' or is '!' '(' ')').
  let mut paths: Vec<&str> = Vec::new();
  while let Some(&t) = args.peek() {
    if t.starts_with('-') || t == "!" || t == "(" || t == ")" {
      break;
    }
    paths.push(t);
    args.next();
  }
  if paths.is_empty() {
    paths.push(".");
  }

  let mut preds: Vec<Pred> = Vec::new();
  let mut actions: Vec<Action<'_>> = Vec::new();
  let mut max_depth = usize::MAX;
  let mut min_depth = 0usize;
  let mut negate_next = false;

  let glob = |pat: &str, icase: bool| -> Result<globset::GlobMatcher, globset::Error> {
    Ok(
      GlobBuilder::new(pat)
        .case_insensitive(icase)
        .literal_separator(false)
        .build()?
        .compile_matcher(),
    )
  };

  macro_rules! push_pred {
    ($p:expr) => {{
      let p = $p;
      preds.push(if negate_next {
        Pred::Not(Box::new(p))
      } else {
        p
      });
      negate_next = false;
    }};
  }

  while let Some(tok) = args.next() {
    match tok {
      "!" | "-not" => negate_next = !negate_next,
      "-name" | "-iname" => match args.next() {
        Some(p) => match glob(p, tok == "-iname") {
          Ok(m) => push_pred!(Pred::Name(m)),
          Err(e) => return err(&format!("bad glob {p}: {e}")),
        },
        None => return err("-name needs an argument"),
      },
      "-path" | "-ipath" | "-wholename" => match args.next() {
        Some(p) => match glob(p, tok == "-ipath") {
          Ok(m) => push_pred!(Pred::Path(m)),
          Err(e) => return err(&format!("bad glob {p}: {e}")),
        },
        None => return err("-path needs an argument"),
      },
      "-type" => match args.next() {
        Some(t) if t.len() == 1 => push_pred!(Pred::Type(t.chars().next().unwrap())),
        _ => return err("-type needs f/d/l"),
      },
      "-empty" => push_pred!(Pred::Empty),
      "-maxdepth" => match args.next().and_then(|s| s.parse().ok()) {
        Some(n) => max_depth = n,
        None => return err("-maxdepth needs a number"),
      },
      "-mindepth" => match args.next().and_then(|s| s.parse().ok()) {
        Some(n) => min_depth = n,
        None => return err("-mindepth needs a number"),
      },
      "-mtime" => match args.next().and_then(parse_num_cmp) {
        Some((n, c)) => push_pred!(Pred::Mtime(n, c)),
        None => return err("-mtime needs a number"),
      },
      "-mmin" => match args.next().and_then(parse_num_cmp) {
        Some((n, c)) => push_pred!(Pred::Mmin(n, c)),
        None => return err("-mmin needs a number"),
      },
      "-newer" => match args.next() {
        Some(f) => {
          if let Ok(meta) = std::fs::metadata(f) {
            if let Ok(mtime) = meta.modified() {
              push_pred!(Pred::Newer(mtime))
            } else {
              return err(&format!("{f} mtime read failed"));
            }
          } else {
            return err(&format!("{f} not found"));
          }
        }
        None => return err("-newer needs a file"),
      },
      "-size" => match args.next().and_then(parse_size) {
        Some((n, c)) => push_pred!(Pred::Size(n, c)),
        None => return err("-size needs a number"),
      },
      "-inum" => match args.next().and_then(|s| s.parse().ok()) {
        Some(n) => push_pred!(Pred::Inum(n)),
        None => return err("-inum needs a number"),
      },
      "-links" => match args.next().and_then(parse_num_cmp) {
        Some((n, c)) => push_pred!(Pred::Links(n as u64, c)),
        None => return err("-links needs a number"),
      },
      "-perm" => match args.next().and_then(parse_perm) {
        Some((n, c)) => push_pred!(Pred::Perm(n, c)),
        None => return err("-perm needs an octal mode"),
      },
      "-executable" => push_pred!(Pred::Executable),
      "-user" => match args.next().and_then(parse_uid) {
        Some(u) => push_pred!(Pred::User(u)),
        None => return err("-user needs a valid username or uid"),
      },
      "-group" => match args.next().and_then(parse_gid) {
        Some(g) => push_pred!(Pred::Group(g)),
        None => return err("-group needs a valid groupname or gid"),
      },
      "-prune" => push_pred!(Pred::Prune),
      "-quit" => actions.push(Action::Quit),
      "-print" => actions.push(Action::Print),
      "-print0" => actions.push(Action::Print0),
      "-delete" => actions.push(Action::Delete),
      "-exec" => {
        let mut cmd = Vec::new();
        let mut batch = false;
        loop {
          match args.next() {
            Some(";") => break,
            Some("+") => {
              batch = true;
              break;
            }
            Some(a) => cmd.push(a),
            None => return err("-exec not terminated by ; or +"),
          }
        }
        actions.push(Action::Exec { argv: cmd, batch });
      }
      other => return err(&format!("unsupported predicate: {other}")),
    }
  }

  if actions.is_empty() {
    actions.push(Action::Print);
  }

  let mut out = BufWriter::with_capacity(OUT_BUF_CAP, RawStdout);
  let mut rc = 0;
  let mut batch_paths: Vec<std::ffi::OsString> = Vec::new();
  let now = SystemTime::now();

  'outer: for start in &paths {
    let mut walker = WalkDir::new(start)
      .min_depth(min_depth)
      .max_depth(max_depth)
      .into_iter();
    while let Some(entry) = walker.next() {
      let entry = match entry {
        Ok(e) => e,
        Err(e) => {
          eprintln!("find: {e}");
          rc = 1;
          continue;
        }
      };
      // Cache `lstat` metadata per entry so multiple metadata predicates do at
      // most one stat syscall.
      let mut meta_cache: Option<Option<std::fs::Metadata>> = None;
      if !preds
        .iter()
        .all(|p| eval(p, &entry, &mut walker, &mut meta_cache, now))
      {
        continue;
      }
      let p = entry.path();
      let raw_bytes = p.as_os_str().as_bytes();
      for act in &actions {
        match act {
          Action::Quit => break 'outer,
          Action::Print => {
            let _ = out.write_all(raw_bytes);
            let _ = out.write_all(b"\n");
          }
          Action::Print0 => {
            let _ = out.write_all(raw_bytes);
            let _ = out.write_all(b"\0");
          }
          Action::Delete => {
            let r = if entry.file_type().is_dir() {
              std::fs::remove_dir(p)
            } else {
              std::fs::remove_file(p)
            };
            if let Err(e) = r {
              eprintln!("find: cannot delete '{}': {e}", p.display());
              rc = 1;
            }
          }
          Action::Exec { argv, batch } => {
            if *batch {
              batch_paths.push(p.as_os_str().to_os_string());
            } else {
              let _ = out.flush();
              if !run_exec_single(argv, p.as_os_str()) {
                rc = 1;
              }
            }
          }
        }
      }
    }
  }

  let _ = out.flush();

  // Deferred `-exec ... +` batch.
  if !batch_paths.is_empty() {
    for act in &actions {
      if let Action::Exec { argv, batch: true } = act {
        if !run_exec_batch(argv, &batch_paths) {
          rc = 1;
        }
      }
    }
  }

  rc
}

#[inline]
fn cached_meta<'a>(
  e: &walkdir::DirEntry,
  cache: &'a mut Option<Option<std::fs::Metadata>>,
) -> Option<&'a std::fs::Metadata> {
  cache.get_or_insert_with(|| e.metadata().ok()).as_ref()
}

fn eval(
  p: &Pred,
  e: &walkdir::DirEntry,
  walker: &mut walkdir::IntoIter,
  meta_cache: &mut Option<Option<std::fs::Metadata>>,
  now: SystemTime,
) -> bool {
  match p {
    Pred::Not(inner) => !eval(inner, e, walker, meta_cache, now),
    Pred::Name(m) => m.is_match(std::path::Path::new(e.file_name())),
    Pred::Path(m) => m.is_match(e.path()),
    Pred::Type(t) => {
      let ft = e.file_type();
      match t {
        'f' => ft.is_file(),
        'd' => ft.is_dir(),
        'l' => ft.is_symlink(),
        _ => false,
      }
    }
    Pred::Empty => {
      let ft = e.file_type();
      if ft.is_file() {
        cached_meta(e, meta_cache).map(|m| m.len() == 0).unwrap_or(false)
      } else if ft.is_dir() {
        std::fs::read_dir(e.path())
          .map(|mut d| d.next().is_none())
          .unwrap_or(false)
      } else {
        false
      }
    }
    Pred::Prune => {
      walker.skip_current_dir();
      true
    }
    Pred::Mtime(n, c) => cached_meta(e, meta_cache)
      .and_then(|m| m.modified().ok())
      .and_then(|mt| now.duration_since(mt).ok())
      .map(|elapsed| {
        let days = (elapsed.as_secs() / 86400) as i64;
        match c {
          '+' => days > *n,
          '-' => days < *n,
          _ => days == *n,
        }
      })
      .unwrap_or(false),
    Pred::Mmin(n, c) => cached_meta(e, meta_cache)
      .and_then(|m| m.modified().ok())
      .and_then(|mt| now.duration_since(mt).ok())
      .map(|elapsed| {
        let mins = (elapsed.as_secs() / 60) as i64;
        match c {
          '+' => mins > *n,
          '-' => mins < *n,
          _ => mins == *n,
        }
      })
      .unwrap_or(false),
    Pred::Newer(time) => cached_meta(e, meta_cache)
      .and_then(|m| m.modified().ok())
      .map(|m| m > *time)
      .unwrap_or(false),
    Pred::Size(n, c) => cached_meta(e, meta_cache)
      .map(|m| {
        let size = m.len();
        match c {
          '+' => size > *n,
          '-' => size < *n,
          _ => size == *n,
        }
      })
      .unwrap_or(false),
    Pred::Inum(n) => cached_meta(e, meta_cache)
      .map(|m| m.ino() == *n)
      .unwrap_or(false),
    Pred::Links(n, c) => cached_meta(e, meta_cache)
      .map(|m| {
        let links = m.nlink();
        match c {
          '+' => links > *n,
          '-' => links < *n,
          _ => links == *n,
        }
      })
      .unwrap_or(false),
    Pred::Perm(n, c) => cached_meta(e, meta_cache)
      .map(|m| {
        let mode = m.mode() & 0o7777;
        match c {
          '-' => (mode & *n) == *n,
          '/' | '+' => (mode & *n) != 0 || *n == 0,
          _ => mode == *n,
        }
      })
      .unwrap_or(false),
    Pred::Executable => {
      use std::ffi::CString;
      if let Ok(cpath) = CString::new(e.path().as_os_str().as_bytes()) {
        unsafe { libc::access(cpath.as_ptr(), libc::X_OK) == 0 }
      } else {
        false
      }
    }
    Pred::User(u) => cached_meta(e, meta_cache)
      .map(|m| m.uid() == *u)
      .unwrap_or(false),
    Pred::Group(g) => cached_meta(e, meta_cache)
      .map(|m| m.gid() == *g)
      .unwrap_or(false),
  }
}

/// Run `-exec ... ;` without intermediate String allocations.
fn run_exec_single(template: &[&str], path: &std::ffi::OsStr) -> bool {
  let Some((&cmd, rest)) = template.split_first() else {
    return false;
  };
  let mut c = Command::new(cmd);
  let mut saw_brace = false;
  for &tok in rest {
    if tok == "{}" {
      saw_brace = true;
      c.arg(path);
    } else {
      c.arg(tok);
    }
  }
  if !saw_brace {
    c.arg(path);
  }
  match c.status() {
    Ok(s) => s.success(),
    Err(e) => {
      eprintln!("find: {cmd}: {e}");
      false
    }
  }
}

/// Run `-exec ... +` batch without cloning template/path strings.
fn run_exec_batch(template: &[&str], paths: &[std::ffi::OsString]) -> bool {
  let Some((&cmd, rest)) = template.split_first() else {
    return false;
  };
  let mut c = Command::new(cmd);
  let mut saw_brace = false;
  for &tok in rest {
    if tok == "{}" {
      saw_brace = true;
      c.args(paths);
    } else {
      c.arg(tok);
    }
  }
  if !saw_brace {
    c.args(paths);
  }
  match c.status() {
    Ok(s) => s.success(),
    Err(e) => {
      eprintln!("find: {cmd}: {e}");
      false
    }
  }
}

fn err(msg: &str) -> i32 {
  eprintln!("find: {msg}");
  2
}
