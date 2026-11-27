use crate::applets::applet_tables::applets;
use crate::applets::applet_tables::Entrypoint;
use crate::applets::applet_tables::InstallLoc;
use crate::libbb::default_error_retval::xfunc_error_retval;
use crate::libbb::ptr_to_globals::bb_errno;
use libc;
use std::ffi::CStr;
use std::ffi::CString;
use std::io::{self, BufWriter, Write};
use std::path::Path;

pub unsafe fn string_array_len(argv: *mut *mut libc::c_char) -> libc::c_uint {
  let mut start: *mut *mut libc::c_char = argv;
  let mut current: *mut *mut libc::c_char = argv;
  while !(*current).is_null() {
    current = current.offset(1)
  }
  return current.offset_from(start) as libc::c_long as libc::c_uint;
}

pub unsafe fn bb_show_usage() -> ! {
  let aname = ptr_to_str(applet_name);
  let usage_msg = usage(&aname).expect("Applet usage failed.");
  println!("Usage: {} {}", aname, usage_msg);
  crate::libbb::xfunc_die::xfunc_die();
}

/* The code below can well be in applets/applets.c, as it is used only
 * for busybox binary, not "individual" binaries.
 * However, keeping it here and linking it into libbusybox.so
 * (together with remaining tiny applets/applets.o)
 * makes it possible to avoid --whole-archive at link time.
 * This makes (shared busybox) + libbusybox smaller.
 * (--gc-sections would be even better....)
 */
pub static mut applet_name: *const libc::c_char = std::ptr::null();

/* create (sym)links for each applet */
fn install_links(
  rustybox_path: &Path,
  use_symbolic_links: bool,
  custom_install_dir: Option<&Path>,
) {
  let lf = if use_symbolic_links {
    std::os::unix::fs::symlink
  } else {
    std::fs::hard_link
  };

  for app in applets.iter() {
    let default_dst_str = install_loc_to_str(app.install_loc);
    let dst = custom_install_dir
      .unwrap_or_else(|| Path::new(default_dst_str))
      .join(app.name);

    eprintln!(
      "linky linkin {} -> {}",
      rustybox_path.display(),
      dst.display()
    );
    lf(rustybox_path, dst).expect("Failed to link!");
  }
}

unsafe fn print_rustybox_help() {
  /* -1 prevent last comma to be in the very last pos */
  let output_width = crate::libbb::xfuncs::get_terminal_width(2) - 1;

  // TODO: add version info to this banner.
  eprintln!(
    "\
█▀▀█ █  █ █▀▀ ▀▀█▀▀ █  █ █▀▀▄ █▀▀█ █ █
█▄▄▀ █  █ ▀▀█   █   █▄▄█ █▀▀▄ █  █ ▄▀▄
▀ ▀▀  ▀▀▀ ▀▀▀   ▀   ▄▄▄█ ▀▀▀  ▀▀▀▀ ▀ ▀

RustyBox is a BusyBox fork written entirely in Rust. Kudos go to
the developers of the BusyBox and c2rust projects!

Usage: rustybox [function [arguments]...]
   or: rustybox --list[-full]
   or: rustybox --install [-s] [DIR]
   or: function [arguments]...

\tRustyBox is a multi-call binary that combines many common Unix
\tutilities into a single executable.  Most people will create a
\tlink to rustybox for each function they wish to use and RustyBox
\twill act like whatever it was invoked as.

Functions:"
  );

  let mut col: libc::c_int = 0;
  for app in applets.iter() {
    let len2 = app.name.len() + 2;
    if col >= output_width - len2 as i32 {
      eprintln!(",");
      col = 0
    }
    if col == 0 {
      col = 6;
      eprint!("\t")
    } else {
      eprint!(", ")
    }
    eprint!("{}", app.name);
    col += len2 as i32;
  }
  eprintln!();
}

unsafe fn rustybox_main(argv: &[&str]) -> i32 {
  if argv.len() == 1 {
    /* Called without arguments */
    print_rustybox_help();
    return 0;
  } else {
    if argv[1] == "--version" || argv[1] == "-V" {
      println!("rustybox {} (full edition)", env!("CARGO_PKG_VERSION"));
      println!("commit:   {}", env!("RB_GIT_SHA"));
      println!("built:    {}", env!("RB_BUILD_DATE"));
      println!("target:   {}", env!("RB_TARGET"));
      println!("args:     {}", env!("RB_BUILD_ARGS"));
      println!("repo:     https://github.com/8b-is/rustybox");
      println!("site:     https://rustybox.io");
      println!("userland: kernel8 + vakedkernel 🜂 + entheai sandboxes");
      return 0;
    }

    if argv[1] == "--list" {
      let stdout = io::stdout();
      let mut out = BufWriter::with_capacity(64 * 1024, stdout.lock());
      for applet in applets.iter() {
        let _ = writeln!(out, "{}", applet.name);
      }
      let _ = out.flush();
      return 0;
    }
    if argv[1] == "--list-full" {
      let stdout = io::stdout();
      let mut out = BufWriter::with_capacity(64 * 1024, stdout.lock());
      for applet in applets.iter() {
        let _ = writeln!(out, "{}{}", &install_loc_to_str(applet.install_loc)[1..], applet.name);
      }
      let _ = out.flush();
      return 0;
    }

    if argv[1] == "--install" {
      // According to the docs using this can have negative security
      // implications in some scenarios. In the future we should ask the user to
      // confirm this value.
      let current_exe = std::env::current_exe()
        .expect("Unable to get std::env::current_exe()")
        .canonicalize()
        .expect("Could not get absolute path of the rustybox executable.");

      /* busybox --install [-s] [DIR]:
       * -s: make symlinks
       * DIR: directory to install links to
       */
      let use_symbolic_links = (argv.len() > 2) && (argv[2] == "-s");
      let custom_dir = argv
        .get(if use_symbolic_links { 3 } else { 2 })
        .map(Path::new);
      install_links(&current_exe, use_symbolic_links, custom_dir);
      return 0;
    }

    if argv[1] == "--help" {
      /* "busybox --help [<applet>]" */
      if argv.len() < 3 {
        // Missing the applet to ask for help with.
        print_rustybox_help();
        return 0;
      } else {
        /* convert to "<applet> --help" */
        run_applet_and_exit(&argv[2], &[argv[2].clone(), "--help".into()]);
      }
    }

    /* "busybox <applet> arg1 arg2 ..." */
    /* We support "busybox /a/path/to/applet args..." too. Allows for
     * "#!/bin/busybox"-style wrappers */
    let name = argv[1].rsplit('/').next().unwrap_or(argv[1]);
    run_applet_and_exit(name, &argv[1..]);
  }
}

unsafe fn run_applet_no_and_exit(applet_no: usize, name: &str, argv: &[&str]) -> ! {
  let argc = argv.len() as i32;

  // Special case. POSIX says "test --help" should be no different from e.g.
  // "test --foo". Thus for "test", we skip --help check. "true" and "false" are
  // also special.
  let main_name = applets[applet_no].main;
  if main_name != "test" && main_name != "true" && main_name != "false" {
    if argc == 2 && argv[1] == "--help" {
      /* Make "foo --help" exit with 0: */
      applet_name = str_to_ptr(name);
      xfunc_error_retval = 0;
      bb_show_usage();
    }
  }

  // Modern memory-safe backend (MIGRATION.md): if one is wired for this
  // applet, it handles the invocation and we exit with its status; otherwise
  // fall through to the transpiled entrypoint below. Route on the INVOKED name
  // (`name`), not the canonical `main_name` — busybox aliases e.g. zcat→gunzip,
  // fgrep→grep, and the invoked name is what selects behavior (`-c`, fixed).
  if let Some(code) = crate::modern::try_run(name, argv) {
    ::std::process::exit(code);
  }

  /* Materialize C `applet_name` only for legacy C/SafeStyle applets. */
  applet_name = str_to_ptr(name);

  match applets[applet_no].entrypoint {
    Entrypoint::CStyle(f) => {
      xfunc_error_retval = f(argc, str_vec_to_ptrs(argv)) as u8;

      /* Note: applet_main() may also not return (die on a xfunc or such) */
      crate::libbb::xfunc_die::xfunc_die();
    }
    Entrypoint::SafeStyle(f) => f(argv),
  }
}

unsafe fn run_applet_and_exit(name: &str, argv: &[&str]) -> ! {
  if name == "rustybox" || name.starts_with("rustybox-") {
    ::std::process::exit(rustybox_main(argv));
  } else {
    /* O(log N) binary search over compile-time sorted static table */
    match find_applet_by_name(name) {
      None => {
        eprintln!("{}: applet not found", name);

        /* POSIX: "If a command is not found, the exit status shall be 127" */
        ::std::process::exit(127);
      }
      Some(applet_no) => run_applet_no_and_exit(applet_no, name, argv),
    }
  }
}

pub unsafe fn main() {
  #[cfg(unix)]
  libc::signal(libc::SIGPIPE, libc::SIG_IGN);

  // This is absolutely essential to fix bb_errno which is really the same as
  // errno. In the future we should come up with a more elegant approach to
  // interfacing with errno.
  bb_errno = libc::__errno_location();
  *bb_errno = 0;

  let argv: Vec<String> = ::std::env::args().collect();
  let prog = argv
    .first()
    .map(|s| {
      let trimmed = s.trim_start_matches('-');
      trimmed.rsplit('/').next().unwrap_or(trimmed)
    })
    .unwrap_or("rustybox");
  let arg_refs: Vec<&str> = argv.iter().map(String::as_str).collect();
  run_applet_and_exit(prog, &arg_refs)
}

unsafe fn ptr_to_str(strptr: *const libc::c_char) -> String {
  CStr::from_ptr(strptr).to_string_lossy().into_owned()
}

fn str_to_ptr(string: &str) -> *mut libc::c_char {
  CString::new(string.as_bytes())
    .expect("CString::new failed.")
    .into_raw()
}

fn str_vec_to_ptrs(strings: &[&str]) -> *mut *mut libc::c_char {
  let mut ret: Vec<*mut libc::c_char> = Vec::new();
  for arg in strings {
    ret.push(str_to_ptr(arg));
  }
  ret.push(::std::ptr::null_mut());

  // This is necessary because otherwise `ret` is dropped prematurely. We need
  // the pointer to remain valid when calling into C code. Probably introduces a
  // small memory leak, but we'll live with it for now.
  let mut nodrop = ::std::mem::ManuallyDrop::new(ret);
  nodrop.as_mut_ptr()
}

#[inline]
unsafe fn usage(app_name: &str) -> Option<&'static str> {
  applets
    .binary_search_by_key(&app_name, |a| a.name)
    .ok()
    .map(|idx| applets[idx].usage)
}

#[inline]
unsafe fn find_applet_by_name(name: &str) -> Option<usize> {
  applets.binary_search_by_key(&name, |a| a.name).ok()
}

#[inline]
const fn install_loc_to_str(install_loc: InstallLoc) -> &'static str {
  match install_loc {
    InstallLoc::DIR_USR_SBIN => "/usr/sbin/",
    InstallLoc::DIR_USR_BIN => "/usr/bin/",
    InstallLoc::DIR_SBIN => "/sbin/",
    InstallLoc::DIR_BIN => "/bin/",
    InstallLoc::DIR_ROOT => "/",
  }
}
