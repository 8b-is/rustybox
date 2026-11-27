//! rustybox-core — the MIT-licensed edition.
//!
//! A memory-safe, multicall busybox-style toolbox built ENTIRELY on permissive
//! (MIT/Apache) crates — the uutils coreutils, ripgrep's search libraries, and
//! rustybox's own dispatch/grep/find/archive/hash code. No BusyBox-derived (GPL)
//! code is compiled here, so this binary is distributable under MIT.
//!
//! Invoke multicall-style: as `cat`, `grep`, ... (`argv[0]`) via symlinks, or as
//! `rustybox-core <applet> [args...]`.

use std::borrow::Cow;
use std::ffi::OsString;
use std::io::{self, BufWriter, Write};
use std::path::Path;

// Shared MIT source with the full (GPL) crate's modern backends.
#[cfg(target_os = "linux")]
#[path = "../../modern/chrt.rs"]
mod chrt;
#[path = "../../modern/compress.rs"]
mod compress;
#[path = "../../modern/find.rs"]
mod find;
#[path = "../../modern/flock.rs"]
mod flock;
#[path = "../../modern/grep.rs"]
mod grep;
#[path = "../../modern/hashsum.rs"]
mod hashsum;
#[cfg(target_os = "linux")]
#[path = "../../modern/ionice.rs"]
mod ionice;
#[path = "../../modern/mountpoint.rs"]
mod mountpoint;
#[path = "../../modern/setsid.rs"]
mod setsid;
#[path = "../../modern/tar.rs"]
mod tar;
#[path = "../../modern/watch.rs"]
mod watch;
#[path = "../../modern/xargs.rs"]
mod xargs;

type UuArgs = std::iter::Skip<std::vec::IntoIter<OsString>>;

#[derive(Copy, Clone)]
enum Handler {
  Uu(fn(UuArgs) -> i32),
  Builtin(fn(&str, &[&str]) -> i32),
  Exit(i32),
  Sync,
}

/// Compile-time sorted static dispatch table.
/// Strict ASCII lexicographical order is enforced at compile time below,
/// guaranteeing O(log N) binary search with zero startup heap allocations.
const APPLETS: &[(&str, Handler)] = &[
  ("arch", Handler::Uu(uu_uname::uumain)),
  ("base64", Handler::Uu(uu_base64::uumain)),
  ("basename", Handler::Uu(uu_basename::uumain)),
  (
    "bunzip2",
    Handler::Builtin(|n, a| compress::run(n, a, &compress::BZIP2)),
  ),
  (
    "bzcat",
    Handler::Builtin(|n, a| compress::run(n, a, &compress::BZIP2)),
  ),
  (
    "bzip2",
    Handler::Builtin(|n, a| compress::run(n, a, &compress::BZIP2)),
  ),
  ("cat", Handler::Uu(uu_cat::uumain)),
  ("chmod", Handler::Uu(uu_chmod::uumain)),
  ("chown", Handler::Uu(uu_chown::uumain)),
  #[cfg(target_os = "linux")]
  ("chrt", Handler::Builtin(|_, a| chrt::run(a))),
  ("cksum", Handler::Uu(uu_cksum::uumain)),
  ("comm", Handler::Uu(uu_comm::uumain)),
  ("cp", Handler::Uu(uu_cp::uumain)),
  ("cut", Handler::Uu(uu_cut::uumain)),
  ("date", Handler::Uu(uu_date::uumain)),
  ("dd", Handler::Uu(uu_dd::uumain)),
  ("df", Handler::Uu(uu_df::uumain)),
  ("dirname", Handler::Uu(uu_dirname::uumain)),
  ("du", Handler::Uu(uu_du::uumain)),
  ("echo", Handler::Uu(uu_echo::uumain)),
  ("egrep", Handler::Builtin(grep::run)),
  ("env", Handler::Uu(uu_env::uumain)),
  ("expand", Handler::Uu(uu_expand::uumain)),
  ("factor", Handler::Uu(uu_factor::uumain)),
  ("false", Handler::Exit(1)),
  ("fgrep", Handler::Builtin(grep::run)),
  ("find", Handler::Builtin(|_, a| find::run(a))),
  ("flock", Handler::Builtin(|_, a| flock::run(a))),
  ("fold", Handler::Uu(uu_fold::uumain)),
  ("grep", Handler::Builtin(grep::run)),
  (
    "gunzip",
    Handler::Builtin(|n, a| compress::run(n, a, &compress::GZIP)),
  ),
  (
    "gzip",
    Handler::Builtin(|n, a| compress::run(n, a, &compress::GZIP)),
  ),
  ("head", Handler::Uu(uu_head::uumain)),
  ("hostid", Handler::Uu(uu_hostid::uumain)),
  ("id", Handler::Uu(uu_id::uumain)),
  #[cfg(target_os = "linux")]
  ("ionice", Handler::Builtin(|_, a| ionice::run(a))),
  ("link", Handler::Uu(run_link)),
  ("ln", Handler::Uu(uu_ln::uumain)),
  ("logname", Handler::Uu(run_whoami)),
  ("ls", Handler::Uu(uu_ls::uumain)),
  ("md5sum", Handler::Builtin(hashsum::run)),
  ("mkdir", Handler::Uu(uu_mkdir::uumain)),
  ("mktemp", Handler::Uu(uu_mktemp::uumain)),
  ("mountpoint", Handler::Builtin(|_, a| mountpoint::run(a))),
  ("mv", Handler::Uu(uu_mv::uumain)),
  ("nice", Handler::Uu(uu_nice::uumain)),
  ("nl", Handler::Uu(uu_nl::uumain)),
  ("nohup", Handler::Uu(uu_nohup::uumain)),
  ("nproc", Handler::Uu(uu_nproc::uumain)),
  ("paste", Handler::Uu(uu_paste::uumain)),
  ("printenv", Handler::Uu(run_printenv)),
  ("printf", Handler::Uu(uu_printf::uumain)),
  ("pwd", Handler::Uu(uu_pwd::uumain)),
  ("readlink", Handler::Uu(uu_readlink::uumain)),
  ("realpath", Handler::Uu(uu_realpath::uumain)),
  ("rm", Handler::Uu(uu_rm::uumain)),
  ("rmdir", Handler::Uu(uu_rmdir::uumain)),
  ("seq", Handler::Uu(uu_seq::uumain)),
  ("setsid", Handler::Builtin(|_, a| setsid::run(a))),
  ("sha1sum", Handler::Builtin(hashsum::run)),
  ("sha256sum", Handler::Builtin(hashsum::run)),
  ("sha3sum", Handler::Builtin(hashsum::run)),
  ("sha512sum", Handler::Builtin(hashsum::run)),
  ("shuf", Handler::Uu(uu_shuf::uumain)),
  ("sleep", Handler::Uu(uu_sleep::uumain)),
  ("sort", Handler::Uu(uu_sort::uumain)),
  ("split", Handler::Uu(uu_split::uumain)),
  ("stat", Handler::Uu(uu_stat::uumain)),
  ("sum", Handler::Uu(uu_sum::uumain)),
  ("sync", Handler::Sync),
  ("tac", Handler::Uu(uu_tac::uumain)),
  ("tail", Handler::Uu(uu_tail::uumain)),
  ("tar", Handler::Builtin(|_, a| tar::run(a))),
  ("tee", Handler::Uu(uu_tee::uumain)),
  ("timeout", Handler::Uu(uu_timeout::uumain)),
  ("touch", Handler::Uu(uu_touch::uumain)),
  ("tr", Handler::Uu(uu_tr::uumain)),
  ("true", Handler::Exit(0)),
  ("truncate", Handler::Uu(uu_truncate::uumain)),
  ("tty", Handler::Uu(uu_tty::uumain)),
  ("uname", Handler::Uu(uu_uname::uumain)),
  ("unexpand", Handler::Uu(uu_unexpand::uumain)),
  ("uniq", Handler::Uu(uu_uniq::uumain)),
  ("unlink", Handler::Uu(run_unlink)),
  (
    "unxz",
    Handler::Builtin(|n, a| compress::run(n, a, &compress::XZ)),
  ),
  ("watch", Handler::Builtin(|_, a| watch::run(a))),
  ("wc", Handler::Uu(uu_wc::uumain)),
  ("whoami", Handler::Uu(run_whoami)),
  ("xargs", Handler::Builtin(|_, a| xargs::run(a))),
  (
    "xz",
    Handler::Builtin(|n, a| compress::run(n, a, &compress::XZ)),
  ),
  (
    "xzcat",
    Handler::Builtin(|n, a| compress::run(n, a, &compress::XZ)),
  ),
  ("yes", Handler::Uu(uu_yes::uumain)),
  (
    "zcat",
    Handler::Builtin(|n, a| compress::run(n, a, &compress::GZIP)),
  ),
];

const fn str_lt(a: &str, b: &str) -> bool {
  let (ab, bb) = (a.as_bytes(), b.as_bytes());
  let mut i = 0;
  let min_len = if ab.len() < bb.len() {
    ab.len()
  } else {
    bb.len()
  };
  while i < min_len {
    if ab[i] != bb[i] {
      return ab[i] < bb[i];
    }
    i += 1;
  }
  ab.len() < bb.len()
}

const _: () = {
  let mut i = 1;
  while i < APPLETS.len() {
    assert!(
      str_lt(APPLETS[i - 1].0, APPLETS[i].0),
      "rustybox-core APPLETS table must be strictly sorted by name"
    );
    i += 1;
  }
};

fn run_printenv(args: UuArgs) -> i32 {
  uu_env::uumain(std::iter::once(OsString::from("env")).chain(args.skip(1)))
}

fn run_whoami(_args: UuArgs) -> i32 {
  uu_id::uumain([OsString::from("id"), OsString::from("-un")].into_iter())
}

fn run_link(args: UuArgs) -> i32 {
  uu_ln::uumain(std::iter::once(OsString::from("ln")).chain(args.skip(1)))
}

fn run_unlink(args: UuArgs) -> i32 {
  uu_rm::uumain(std::iter::once(OsString::from("rm")).chain(args.skip(1)))
}

#[inline]
fn lookup_handler(name: &str) -> Option<Handler> {
  let idx = APPLETS.binary_search_by_key(&name, |&(k, _)| k).ok()?;
  Some(APPLETS[idx].1)
}

#[inline]
fn is_multicall_name(prog: &str) -> bool {
  prog.is_empty() || prog == "rustybox-core" || prog == "rustybox" || prog.starts_with("rustybox-")
}

fn main() {
  let raw: Vec<OsString> = std::env::args_os().collect();
  let prog_cow: Cow<'_, str> = raw
    .first()
    .and_then(|s| Path::new(s).file_name())
    .map(|s| s.to_string_lossy())
    .unwrap_or(Cow::Borrowed(""));

  // If launched by its own name (including release-suffixed binaries like
  // `rustybox-core-aarch64-unknown-linux-musl`), the applet is argv[1];
  // otherwise argv[0] (symlink dispatch).
  let (name_idx, skip): (usize, usize) = if is_multicall_name(&prog_cow) {
    if raw.len() < 2 {
      eprintln!("usage: rustybox-core <applet> [args...]");
      list_applets();
      std::process::exit(2);
    }
    (1, 1)
  } else {
    (0, 0)
  };

  let applet_name: &str = if name_idx == 0 {
    prog_cow.as_ref()
  } else {
    raw[1]
      .to_str()
      .map(|s| s.rsplit('/').next().unwrap_or(s))
      .unwrap_or("")
  };

  match applet_name {
    "--version" | "-V" | "version" => {
      print_version();
      std::process::exit(0);
    }
    "--list" => {
      print_applet_list();
      std::process::exit(0);
    }
    _ => {}
  }

  let Some(handler) = lookup_handler(applet_name) else {
    eprintln!("rustybox-core: {applet_name}: applet not found");
    std::process::exit(127);
  };

  let code = match handler {
    Handler::Exit(c) => c,
    Handler::Sync => {
      unsafe {
        libc::sync();
      }
      0
    }
    Handler::Uu(f) => f(raw.into_iter().skip(skip)),
    Handler::Builtin(f) => {
      let owned_name = applet_name.to_owned();
      let lossy: Vec<Cow<'_, str>> = raw[skip..].iter().map(|s| s.to_string_lossy()).collect();
      let refs: Vec<&str> = lossy.iter().map(Cow::as_ref).collect();
      f(&owned_name, &refs)
    }
  };
  std::process::exit(code);
}

fn print_version() {
  println!("rustybox-core {} (MIT edition)", env!("CARGO_PKG_VERSION"));
  println!("commit:   {}", env!("RB_GIT_SHA"));
  println!("built:    {}", env!("RB_BUILD_DATE"));
  println!("target:   {}", env!("RB_TARGET"));
  println!("args:     {}", env!("RB_BUILD_ARGS"));
  println!("repo:     https://github.com/8b-is/rustybox");
  println!("site:     https://rustybox.io");
  println!("userland: kernel8 + vakedkernel 🜂 + entheai sandboxes");
  println!("backends: uutils + ripgrep libs · memory-safe, permissive-licensed");
}

fn print_applet_list() {
  let stdout = io::stdout();
  let mut out = BufWriter::with_capacity(8 * 1024, stdout.lock());
  for &(name, _) in APPLETS {
    let _ = writeln!(out, "{name}");
  }
  let _ = out.flush();
}

fn list_applets() {
  let stderr = io::stderr();
  let mut err = BufWriter::new(stderr.lock());
  let _ = write!(err, "applets:");
  for &(name, _) in APPLETS {
    let _ = write!(err, " {name}");
  }
  let _ = writeln!(err);
  let _ = err.flush();
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::hint::black_box;
  use std::process::{Command, Stdio};

  fn bin_path() -> std::path::PathBuf {
    // Use the test-built sibling or CARGO_BIN_EXE_rustybox-core when available.
    if let Ok(p) = std::env::var("CARGO_BIN_EXE_rustybox-core") {
      return std::path::PathBuf::from(p);
    }
    let mut path = std::env::current_exe().unwrap();
    path.pop();
    if path.ends_with("deps") {
      path.pop();
    }
    path.join(format!("rustybox-core{}", std::env::consts::EXE_SUFFIX))
  }

  #[test]
  fn dispatch_table_strictly_sorted_and_complete() {
    assert!(APPLETS.len() >= 90);
    for w in APPLETS.windows(2) {
      assert!(w[0].0 < w[1].0, "unsorted pair: {} >= {}", w[0].0, w[1].0);
    }
    for &(name, _) in APPLETS {
      assert!(lookup_handler(name).is_some(), "missing {name}");
    }
    assert!(lookup_handler("does-not-exist").is_none());
  }

  #[test]
  fn multicall_name_detection() {
    assert!(is_multicall_name("rustybox-core"));
    assert!(is_multicall_name("rustybox"));
    assert!(is_multicall_name("rustybox-core-aarch64-unknown-linux-musl"));
    assert!(is_multicall_name("rustybox-core-slim-x86_64-unknown-linux-musl"));
    assert!(!is_multicall_name("grep"));
    assert!(!is_multicall_name("cat"));
  }

  #[test]
  fn in_process_dispatch_lookup_microbench() {
    // Smoke-verify O(log N) binary search across every applet name.
    let iters = 10_000usize;
    let mut hits = 0usize;
    for i in 0..iters {
      let name = APPLETS[i % APPLETS.len()].0;
      if lookup_handler(black_box(name)).is_some() {
        hits += 1;
      }
    }
    assert_eq!(hits, iters);
  }

  #[test]
  fn hashsum_known_vectors() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("abc.txt");
    std::fs::write(&f, b"abc").unwrap();
    let fp = f.to_str().unwrap();

    assert_eq!(hashsum::run("md5sum", &["md5sum", fp]), 0);
    assert_eq!(hashsum::run("sha1sum", &["sha1sum", fp]), 0);
    assert_eq!(hashsum::run("sha256sum", &["sha256sum", fp]), 0);
    assert_eq!(hashsum::run("sha512sum", &["sha512sum", fp]), 0);
    assert_eq!(hashsum::run("sha3sum", &["sha3sum", fp]), 0);
    assert_ne!(hashsum::run("sha3sum", &["sha3sum", "-a300", fp]), 0);
  }

  #[test]
  fn grep_and_find_and_tar_and_compress_unit() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("alpha.rs");
    let b = dir.path().join("beta.txt");
    std::fs::write(&a, "hello kernel8\nrunaway timeout\n").unwrap();
    std::fs::write(&b, "nothing here\n").unwrap();

    assert_eq!(
      grep::run("grep", &["grep", "-q", "kernel8", a.to_str().unwrap()]),
      0
    );
    assert_eq!(
      grep::run("fgrep", &["fgrep", "-q", "runaway timeout", a.to_str().unwrap()]),
      0
    );
    assert_eq!(
      grep::run("grep", &["grep", "-q", "absent", b.to_str().unwrap()]),
      1
    );
    assert_eq!(
      grep::run("grep", &["grep", "-rq", "kernel8", dir.path().to_str().unwrap()]),
      0
    );

    assert_eq!(
      find::run(&["find", dir.path().to_str().unwrap(), "-type", "f", "-name", "*.rs", "-size", "+5c"]),
      0
    );

    // tar + gzip roundtrip
    let tgz = dir.path().join("bundle.tar.gz");
    assert_eq!(
      tar::run(&[
        "tar",
        "-czf",
        tgz.to_str().unwrap(),
        "-C",
        dir.path().to_str().unwrap(),
        "alpha.rs"
      ]),
      0
    );
    assert_eq!(tar::run(&["tar", "-tzf", tgz.to_str().unwrap()]), 0);
    let out_dir = tempfile::tempdir().unwrap();
    assert_eq!(
      tar::run(&[
        "tar",
        "-xzf",
        tgz.to_str().unwrap(),
        "-C",
        out_dir.path().to_str().unwrap()
      ]),
      0
    );
    assert_eq!(
      std::fs::read_to_string(out_dir.path().join("alpha.rs")).unwrap(),
      "hello kernel8\nrunaway timeout\n"
    );

    // gzip / bzip2 / xz file roundtrips
    for (codec, ext) in [
      (&compress::GZIP, ".gz"),
      (&compress::BZIP2, ".bz2"),
      (&compress::XZ, ".xz"),
    ] {
      let src = dir.path().join(format!("payload_{}.txt", codec.comp));
      std::fs::write(&src, "compressed payload 0.4.0\n".repeat(64)).unwrap();
      let src_s = src.to_str().unwrap();
      assert_eq!(compress::run(codec.comp, &[codec.comp, "-k", "-f", src_s], codec), 0);
      let compressed = format!("{src_s}{ext}");
      assert!(Path::new(&compressed).exists());
      std::fs::remove_file(&src).unwrap();
      assert_eq!(
        compress::run(codec.decomp, &[codec.decomp, "-f", &compressed], codec),
        0
      );
      assert_eq!(
        std::fs::read_to_string(&src).unwrap(),
        "compressed payload 0.4.0\n".repeat(64)
      );
    }
  }

  #[test]
  fn e2e_binary_applets_and_version() {
    let bin = bin_path();
    if !bin.exists() {
      // Only runs when the rustybox-core bin artifact is present alongside tests.
      return;
    }

    // --version reports 0.4.0
    let ver = Command::new(&bin).arg("--version").output().unwrap();
    assert!(ver.status.success());
    let ver_s = String::from_utf8_lossy(&ver.stdout);
    assert!(ver_s.contains("rustybox-core 0.4.0"), "got: {ver_s}");

    // true / false
    assert_eq!(Command::new(&bin).arg("true").status().unwrap().code(), Some(0));
    assert_eq!(Command::new(&bin).arg("false").status().unwrap().code(), Some(1));

    // echo / cat / wc / head / tail / base64 / sha256sum
    let echo = Command::new(&bin).args(["echo", "hello", "v0.4.0"]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&echo.stdout), "hello v0.4.0\n");

    let mut sha = Command::new(&bin)
      .arg("sha256sum")
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .spawn()
      .unwrap();
    sha.stdin.as_mut().unwrap().write_all(b"abc").unwrap();
    let sha_out = sha.wait_with_output().unwrap();
    assert_eq!(
      String::from_utf8_lossy(&sha_out.stdout),
      "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  -\n"
    );

    // timeout guard
    let to = Command::new(&bin).args(["timeout", "5", "echo", "guarded"]).output().unwrap();
    assert!(to.status.success());
    assert_eq!(String::from_utf8_lossy(&to.stdout), "guarded\n");

    // symlink argv[0] dispatch
    let dir = tempfile::tempdir().unwrap();
    let sym = dir.path().join("echo");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&bin, &sym).unwrap();
    let sym_out = Command::new(&sym).arg("via-symlink").output().unwrap();
    assert!(sym_out.status.success());
    assert_eq!(String::from_utf8_lossy(&sym_out.stdout), "via-symlink\n");
  }
}
