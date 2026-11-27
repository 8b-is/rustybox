use std::ffi::OsStr;
use std::io::{self, Read};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::process::Command;

pub fn run(argv: &[&str]) -> i32 {
  let mut args = argv.iter().skip(1).copied().peekable();
  let mut null_sep = false;
  let mut verbose = false;
  let mut max_args = usize::MAX;

  while let Some(&arg) = args.peek() {
    if arg == "-0" || arg == "--null" {
      null_sep = true;
      args.next();
    } else if arg == "-t" || arg == "--verbose" {
      verbose = true;
      args.next();
    } else if arg == "-n" || arg == "--max-args" {
      args.next();
      match args
        .next()
        .and_then(|val| val.parse::<usize>().ok())
        .filter(|&n| n > 0)
      {
        Some(n) => max_args = n,
        None => {
          eprintln!("xargs: max-args requires a positive integer");
          return 1;
        }
      }
    } else if let Some(rest) = arg.strip_prefix("-n") {
      match rest.parse::<usize>().ok().filter(|&n| n > 0) {
        Some(n) => max_args = n,
        None => {
          eprintln!("xargs: max-args requires a positive integer");
          return 1;
        }
      }
      args.next();
    } else if arg == "--" {
      args.next();
      break;
    } else if arg.starts_with('-') {
      // unknown flag, skip
      args.next();
    } else {
      break;
    }
  }

  let mut cmd_args: Vec<&str> = args.collect();
  if cmd_args.is_empty() {
    cmd_args.push("echo");
  }
  let (cmd, base_args) = (cmd_args[0], &cmd_args[1..]);

  let mut input = Vec::with_capacity(64 * 1024);
  if io::stdin().lock().read_to_end(&mut input).is_err() {
    return 1;
  }

  if null_sep {
    #[cfg(unix)]
    {
      let tokens: Vec<&OsStr> = input
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(OsStr::from_bytes)
        .collect();
      return exec_chunks(cmd, base_args, &tokens, max_args, verbose);
    }
    #[cfg(not(unix))]
    {
      let owned: Vec<String> = input
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| String::from_utf8_lossy(s).into_owned())
        .collect();
      let tokens: Vec<&OsStr> = owned.iter().map(|s| OsStr::new(s.as_str())).collect();
      return exec_chunks(cmd, base_args, &tokens, max_args, verbose);
    }
  }

  // Zero-copy `Cow::Borrowed` when stdin is valid UTF-8 (the 99.9% case).
  let input_str = String::from_utf8_lossy(&input);
  let tokens: Vec<&OsStr> = input_str.split_whitespace().map(OsStr::new).collect();
  exec_chunks(cmd, base_args, &tokens, max_args, verbose)
}

fn exec_chunks(
  cmd: &str,
  base_args: &[&str],
  tokens: &[&OsStr],
  max_args: usize,
  verbose: bool,
) -> i32 {
  if tokens.is_empty() {
    return 0;
  }

  let mut exit_code = 0;
  for chunk in tokens.chunks(max_args) {
    if verbose {
      let mut line = String::from(cmd);
      for a in base_args {
        line.push(' ');
        line.push_str(a);
      }
      for t in chunk {
        line.push(' ');
        line.push_str(&t.to_string_lossy());
      }
      eprintln!("{line}");
    }

    match Command::new(cmd).args(base_args).args(chunk).status() {
      Ok(s) => {
        if !s.success() {
          exit_code = 1;
        }
      }
      Err(e) => {
        eprintln!("xargs: {cmd}: {e}");
        return 127;
      }
    }
  }

  exit_code
}

#[allow(dead_code)]
pub fn run_and_exit(argv: &[&str]) -> ! {
  std::process::exit(run(argv));
}
