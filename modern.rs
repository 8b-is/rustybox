//! Modern, memory-safe applet backends.
//!
//! See MIGRATION.md. Each migrated applet routes to an ecosystem crate (uutils,
//! grep-*, ...) when its `modern-<applet>` feature is enabled. `try_run` returns
//! `Some(exit_code)` if a modern backend handled the applet, or `None` to fall
//! through to the transpiled `<applet>_main`.
//!
//! Integration is at the library level (no subprocessing) so everything links
//! into the single multicall binary. Dispatch uses a compile-time sorted static
//! table with O(log N) binary search and zero dispatch-time heap allocations.

#[cfg(feature = "modern-chrt")]
pub mod chrt;
#[cfg(any(
  feature = "modern-gzip",
  feature = "modern-bzip2",
  feature = "modern-xz"
))]
mod compress;
#[cfg(feature = "modern-find")]
pub mod find;
#[cfg(feature = "modern-flock")]
pub mod flock;
#[cfg(feature = "modern-grep")]
mod grep;
#[cfg(feature = "modern-hashsum")]
pub mod hashsum;
#[cfg(feature = "modern-ifconfig")]
pub mod ifconfig;
#[cfg(feature = "modern-init")]
pub mod init;
#[cfg(feature = "modern-ionice")]
pub mod ionice;
#[cfg(feature = "modern-ip")]
mod ip;
#[cfg(feature = "modern-mount")]
pub mod mount;
#[cfg(feature = "modern-mountpoint")]
pub mod mountpoint;
#[cfg(feature = "modern-setsid")]
pub mod setsid;
#[cfg(feature = "modern-spherepop")]
pub mod spherepop;
#[cfg(feature = "extras-st")]
pub mod st;
#[cfg(feature = "modern-tar")]
mod tar;
#[cfg(feature = "modern-umount")]
pub mod umount;
#[cfg(feature = "modern-watch")]
pub mod watch;
#[cfg(feature = "modern-xargs")]
pub mod xargs;

use std::ffi::OsString;

type ModernFn = fn(&str, &[&str]) -> Option<i32>;

macro_rules! uu_entry {
  ($feat:literal, $name:literal, $crate_ident:ident) => {
    #[cfg(feature = $feat)]
    ($name, |_, argv| {
      Some($crate_ident::uumain(argv.iter().map(OsString::from)))
    })
  };
}

/// Compile-time sorted static dispatch table for modern backends.
/// Strict ASCII lexicographical ordering is enforced at compile time below.
const DISPATCH: &[(&str, ModernFn)] = &[
  #[cfg(feature = "modern-uname")]
  ("arch", |_, argv| {
    Some(uu_uname::uumain(argv.iter().map(OsString::from)))
  }),
  uu_entry!("modern-base64", "base64", uu_base64),
  uu_entry!("modern-basename", "basename", uu_basename),
  #[cfg(feature = "modern-bzip2")]
  ("bunzip2", |n, a| Some(compress::run(n, a, &compress::BZIP2))),
  #[cfg(feature = "modern-bzip2")]
  ("bzcat", |n, a| Some(compress::run(n, a, &compress::BZIP2))),
  #[cfg(feature = "modern-bzip2")]
  ("bzip2", |n, a| Some(compress::run(n, a, &compress::BZIP2))),
  uu_entry!("modern-cat", "cat", uu_cat),
  uu_entry!("modern-chmod", "chmod", uu_chmod),
  uu_entry!("modern-chown", "chown", uu_chown),
  #[cfg(feature = "modern-chrt")]
  ("chrt", |_, a| Some(chrt::run(a))),
  uu_entry!("modern-cksum", "cksum", uu_cksum),
  uu_entry!("modern-comm", "comm", uu_comm),
  uu_entry!("modern-cp", "cp", uu_cp),
  uu_entry!("modern-cut", "cut", uu_cut),
  uu_entry!("modern-date", "date", uu_date),
  uu_entry!("modern-dd", "dd", uu_dd),
  uu_entry!("modern-df", "df", uu_df),
  uu_entry!("modern-dirname", "dirname", uu_dirname),
  uu_entry!("modern-du", "du", uu_du),
  uu_entry!("modern-echo", "echo", uu_echo),
  #[cfg(feature = "modern-grep")]
  ("egrep", |n, a| Some(grep::run(n, a))),
  uu_entry!("modern-env", "env", uu_env),
  uu_entry!("modern-expand", "expand", uu_expand),
  uu_entry!("modern-factor", "factor", uu_factor),
  #[cfg(feature = "modern-false")]
  ("false", |_, _| Some(1)),
  #[cfg(feature = "modern-grep")]
  ("fgrep", |n, a| Some(grep::run(n, a))),
  #[cfg(feature = "modern-find")]
  ("find", |_, a| Some(find::run(a))),
  #[cfg(feature = "modern-flock")]
  ("flock", |_, a| Some(flock::run(a))),
  uu_entry!("modern-fold", "fold", uu_fold),
  #[cfg(feature = "modern-grep")]
  ("grep", |n, a| Some(grep::run(n, a))),
  #[cfg(feature = "modern-gzip")]
  ("gunzip", |n, a| Some(compress::run(n, a, &compress::GZIP))),
  #[cfg(feature = "modern-gzip")]
  ("gzip", |n, a| Some(compress::run(n, a, &compress::GZIP))),
  uu_entry!("modern-head", "head", uu_head),
  uu_entry!("modern-hostid", "hostid", uu_hostid),
  uu_entry!("modern-id", "id", uu_id),
  #[cfg(feature = "modern-ifconfig")]
  ("ifconfig", |_, a| Some(ifconfig::run(a))),
  #[cfg(feature = "modern-init")]
  ("init", |_, a| Some(init::run(a))),
  #[cfg(feature = "modern-ionice")]
  ("ionice", |_, a| Some(ionice::run(a))),
  #[cfg(feature = "modern-ip")]
  ("ip", |_, a| ip::run(a)),
  #[cfg(feature = "modern-link")]
  ("link", |_, argv| {
    Some(uu_ln::uumain(
      std::iter::once(OsString::from("ln")).chain(argv.iter().skip(1).map(OsString::from)),
    ))
  }),
  #[cfg(feature = "modern-init")]
  ("linuxrc", |_, a| Some(init::run(a))),
  uu_entry!("modern-ln", "ln", uu_ln),
  #[cfg(any(feature = "modern-whoami", feature = "modern-logname"))]
  ("logname", |_, _| {
    Some(uu_id::uumain(
      [OsString::from("id"), OsString::from("-un")].into_iter(),
    ))
  }),
  uu_entry!("modern-ls", "ls", uu_ls),
  #[cfg(feature = "modern-hashsum")]
  ("md5sum", |n, a| Some(hashsum::run(n, a))),
  uu_entry!("modern-mkdir", "mkdir", uu_mkdir),
  uu_entry!("modern-mktemp", "mktemp", uu_mktemp),
  #[cfg(feature = "modern-mount")]
  ("mount", |_, a| Some(mount::run(a))),
  #[cfg(feature = "modern-mountpoint")]
  ("mountpoint", |_, a| Some(mountpoint::run(a))),
  uu_entry!("modern-mv", "mv", uu_mv),
  uu_entry!("modern-nice", "nice", uu_nice),
  uu_entry!("modern-nl", "nl", uu_nl),
  uu_entry!("modern-nohup", "nohup", uu_nohup),
  uu_entry!("modern-nproc", "nproc", uu_nproc),
  uu_entry!("modern-paste", "paste", uu_paste),
  #[cfg(feature = "modern-printenv")]
  ("printenv", |_, argv| {
    Some(uu_env::uumain(
      std::iter::once(OsString::from("env")).chain(argv.iter().skip(1).map(OsString::from)),
    ))
  }),
  uu_entry!("modern-printf", "printf", uu_printf),
  uu_entry!("modern-pwd", "pwd", uu_pwd),
  uu_entry!("modern-readlink", "readlink", uu_readlink),
  uu_entry!("modern-realpath", "realpath", uu_realpath),
  uu_entry!("modern-rm", "rm", uu_rm),
  uu_entry!("modern-rmdir", "rmdir", uu_rmdir),
  uu_entry!("modern-seq", "seq", uu_seq),
  #[cfg(feature = "modern-setsid")]
  ("setsid", |_, a| Some(setsid::run(a))),
  #[cfg(feature = "modern-hashsum")]
  ("sha1sum", |n, a| Some(hashsum::run(n, a))),
  #[cfg(feature = "modern-hashsum")]
  ("sha256sum", |n, a| Some(hashsum::run(n, a))),
  #[cfg(feature = "modern-hashsum")]
  ("sha3sum", |n, a| Some(hashsum::run(n, a))),
  #[cfg(feature = "modern-hashsum")]
  ("sha512sum", |n, a| Some(hashsum::run(n, a))),
  uu_entry!("modern-shuf", "shuf", uu_shuf),
  uu_entry!("modern-sleep", "sleep", uu_sleep),
  uu_entry!("modern-sort", "sort", uu_sort),
  #[cfg(feature = "modern-spherepop")]
  ("spherepop", |_, a| Some(spherepop::run(a))),
  uu_entry!("modern-split", "split", uu_split),
  #[cfg(feature = "extras-st")]
  ("st", |_, a| Some(st::run(a))),
  uu_entry!("modern-stat", "stat", uu_stat),
  uu_entry!("modern-sum", "sum", uu_sum),
  #[cfg(feature = "modern-sync")]
  ("sync", |_, _| {
    nix::unistd::sync();
    Some(0)
  }),
  uu_entry!("modern-tac", "tac", uu_tac),
  uu_entry!("modern-tail", "tail", uu_tail),
  #[cfg(feature = "modern-tar")]
  ("tar", |_, a| Some(tar::run(a))),
  uu_entry!("modern-tee", "tee", uu_tee),
  uu_entry!("modern-timeout", "timeout", uu_timeout),
  uu_entry!("modern-touch", "touch", uu_touch),
  uu_entry!("modern-tr", "tr", uu_tr),
  #[cfg(feature = "extras-st")]
  ("tree", |_, a| Some(st::run(a))),
  #[cfg(feature = "modern-true")]
  ("true", |_, _| Some(0)),
  uu_entry!("modern-truncate", "truncate", uu_truncate),
  uu_entry!("modern-tty", "tty", uu_tty),
  #[cfg(feature = "modern-umount")]
  ("umount", |_, a| Some(umount::run(a))),
  uu_entry!("modern-uname", "uname", uu_uname),
  uu_entry!("modern-unexpand", "unexpand", uu_unexpand),
  uu_entry!("modern-uniq", "uniq", uu_uniq),
  #[cfg(feature = "modern-unlink")]
  ("unlink", |_, argv| {
    Some(uu_rm::uumain(
      std::iter::once(OsString::from("rm")).chain(argv.iter().skip(1).map(OsString::from)),
    ))
  }),
  #[cfg(feature = "modern-xz")]
  ("unxz", |n, a| Some(compress::run(n, a, &compress::XZ))),
  #[cfg(feature = "modern-watch")]
  ("watch", |_, a| Some(watch::run(a))),
  uu_entry!("modern-wc", "wc", uu_wc),
  #[cfg(feature = "modern-whoami")]
  ("whoami", |_, _| {
    Some(uu_id::uumain(
      [OsString::from("id"), OsString::from("-un")].into_iter(),
    ))
  }),
  #[cfg(feature = "modern-xargs")]
  ("xargs", |_, a| Some(xargs::run(a))),
  #[cfg(feature = "modern-xz")]
  ("xz", |n, a| Some(compress::run(n, a, &compress::XZ))),
  #[cfg(feature = "modern-xz")]
  ("xzcat", |n, a| Some(compress::run(n, a, &compress::XZ))),
  uu_entry!("modern-yes", "yes", uu_yes),
  #[cfg(feature = "modern-gzip")]
  ("zcat", |n, a| Some(compress::run(n, a, &compress::GZIP))),
];

const fn str_lt(a: &str, b: &str) -> bool {
  let (ab, bb) = (a.as_bytes(), b.as_bytes());
  let mut i = 0;
  let min_len = if ab.len() < bb.len() { ab.len() } else { bb.len() };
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
  while i < DISPATCH.len() {
    assert!(
      str_lt(DISPATCH[i - 1].0, DISPATCH[i].0),
      "modern::DISPATCH must be strictly sorted by applet name"
    );
    i += 1;
  }
};

#[inline]
pub fn try_run(name: &str, argv: &[&str]) -> Option<i32> {
  let idx = DISPATCH.binary_search_by_key(&name, |&(k, _)| k).ok()?;
  (DISPATCH[idx].1)(name, argv)
}
