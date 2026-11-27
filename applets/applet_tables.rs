use libc;

/* * applets.h - a listing of all busybox applets.
*
* If you write a new applet, you need to add an entry to this list to make
* busybox aware of it.
*/
/*
name  - applet name as it is typed on command line
help  - applet name, converted to C (ether-wake: help = ether_wake)
main  - corresponding <applet>_main to call (bzcat: main = bunzip2)
l     - location to install link to: [/usr]/[s]bin
s     - suid type:
        SUID_REQUIRE: will complain if busybox isn't suid
        and is run by non-root (applet_main() will not be called at all)
        SUID_DROP: will drop suid prior to applet_main()
        SUID_MAYBE: neither of the above
        (every instance of SUID_REQUIRE and SUID_MAYBE
        needs to be justified in comment)
        NB: please update FEATURE_SUID help text whenever you add/remove
        SUID_REQUIRE or SUID_MAYBE applet.
*/

#[derive(Copy, Clone)]
pub enum InstallLoc {
  DIR_USR_SBIN,
  DIR_USR_BIN,
  DIR_SBIN,
  DIR_BIN,
  DIR_ROOT,
}

pub enum Entrypoint {
  CStyle(unsafe fn(_: libc::c_int, _: *mut *mut libc::c_char) -> libc::c_int),
  SafeStyle(fn(&[&str]) -> !),
}

pub struct applet {
  pub name: &'static str,
  pub main: &'static str,
  pub entrypoint: Entrypoint,
  pub install_loc: InstallLoc,
  pub usage: &'static str,
}

// Compile-time static sorted applet dispatch table (zero startup heap allocations,
// O(log N) binary search in libbb::appletlib).
pub const applets: &[applet] = &[

  #[cfg(feature = "test-bracket1")]
  applet {
    name: "[",
    main: "test",
    entrypoint: Entrypoint::CStyle(crate::coreutils::test::test_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/["),
  },
  #[cfg(feature = "test-bracket2")]
  applet {
    name: "[[",
    main: "test",
    entrypoint: Entrypoint::CStyle(crate::coreutils::test::test_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/[["),
  },
  #[cfg(feature = "acpid")]
  applet {
    name: "acpid",
    main: "acpid",
    entrypoint: Entrypoint::CStyle(crate::util_linux::acpid::acpid_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/acpid"),
  },
  #[cfg(feature = "add-shell")]
  applet {
    name: "add-shell",
    main: "add_remove_shell",
    entrypoint: Entrypoint::CStyle(crate::loginutils::add_remove_shell::add_remove_shell_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/add-shell"),
  },
  #[cfg(feature = "addgroup")]
  applet {
    name: "addgroup",
    main: "addgroup",
    entrypoint: Entrypoint::CStyle(crate::loginutils::addgroup::addgroup_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/addgroup"),
  },
  #[cfg(feature = "adduser")]
  applet {
    name: "adduser",
    main: "adduser",
    entrypoint: Entrypoint::CStyle(crate::loginutils::adduser::adduser_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/adduser"),
  },
  #[cfg(feature = "adjtimex")]
  applet {
    name: "adjtimex",
    main: "adjtimex",
    entrypoint: Entrypoint::CStyle(crate::miscutils::adjtimex::adjtimex_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/adjtimex"),
  },
  #[cfg(feature = "arch")]
  applet {
    name: "arch",
    main: "uname",
    entrypoint: Entrypoint::CStyle(crate::coreutils::uname::uname_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/arch"),
  },
  #[cfg(feature = "arp")]
  applet {
    name: "arp",
    main: "arp",
    entrypoint: Entrypoint::CStyle(crate::networking::arp::arp_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/arp"),
  },
  #[cfg(feature = "arping")]
  applet {
    name: "arping",
    main: "arping",
    entrypoint: Entrypoint::CStyle(crate::networking::arping::arping_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/arping"),
  },
  #[cfg(feature = "ash")]
  applet {
    name: "ash",
    main: "ash",
    entrypoint: Entrypoint::CStyle(crate::shell::ash::ash_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/ash"),
  },
  #[cfg(feature = "awk")]
  applet {
    name: "awk",
    main: "awk",
    entrypoint: Entrypoint::CStyle(crate::editors::awk::awk_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/awk"),
  },
  #[cfg(feature = "base64")]
  applet {
    name: "base64",
    main: "base64",
    entrypoint: Entrypoint::CStyle(crate::coreutils::uudecode::base64_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/base64"),
  },
  #[cfg(feature = "basename")]
  applet {
    name: "basename",
    main: "basename",
    entrypoint: Entrypoint::CStyle(crate::coreutils::basename::basename_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/basename"),
  },
  #[cfg(feature = "bc")]
  applet {
    name: "bc",
    main: "bc",
    entrypoint: Entrypoint::CStyle(crate::miscutils::bc::bc_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/bc"),
  },
  #[cfg(feature = "beep")]
  applet {
    name: "beep",
    main: "beep",
    entrypoint: Entrypoint::CStyle(crate::miscutils::beep::beep_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/beep"),
  },
  #[cfg(feature = "blkdiscard")]
  applet {
    name: "blkdiscard",
    main: "blkdiscard",
    entrypoint: Entrypoint::CStyle(crate::util_linux::blkdiscard::blkdiscard_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/blkdiscard"),
  },
  #[cfg(feature = "blkid")]
  applet {
    name: "blkid",
    main: "blkid",
    entrypoint: Entrypoint::CStyle(crate::util_linux::blkid::blkid_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/blkid"),
  },
  #[cfg(feature = "blockdev")]
  applet {
    name: "blockdev",
    main: "blockdev",
    entrypoint: Entrypoint::CStyle(crate::util_linux::blockdev::blockdev_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/blockdev"),
  },
  #[cfg(feature = "bootchartd")]
  applet {
    name: "bootchartd",
    main: "bootchartd",
    entrypoint: Entrypoint::CStyle(crate::init::bootchartd::bootchartd_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/bootchartd"),
  },
  #[cfg(feature = "brctl")]
  applet {
    name: "brctl",
    main: "brctl",
    entrypoint: Entrypoint::CStyle(crate::networking::brctl::brctl_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/brctl"),
  },
  #[cfg(feature = "bunzip2")]
  applet {
    name: "bunzip2",
    main: "bunzip2",
    entrypoint: Entrypoint::CStyle(crate::archival::bbunzip::bunzip2_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/bunzip2"),
  },
  #[cfg(feature = "bzcat")]
  applet {
    name: "bzcat",
    main: "bunzip2",
    entrypoint: Entrypoint::CStyle(crate::archival::bbunzip::bunzip2_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/bzcat"),
  },
  #[cfg(feature = "bzip2")]
  applet {
    name: "bzip2",
    main: "bzip2",
    entrypoint: Entrypoint::CStyle(crate::archival::bzip2::bzip2_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/bzip2"),
  },
  #[cfg(feature = "cal")]
  applet {
    name: "cal",
    main: "cal",
    entrypoint: Entrypoint::CStyle(crate::util_linux::cal::cal_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/cal"),
  },
  #[cfg(feature = "cat")]
  applet {
    name: "cat",
    main: "cat",
    entrypoint: Entrypoint::CStyle(crate::coreutils::cat::cat_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/cat"),
  },
  #[cfg(feature = "chat")]
  applet {
    name: "chat",
    main: "chat",
    entrypoint: Entrypoint::CStyle(crate::miscutils::chat::chat_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/chat"),
  },
  #[cfg(feature = "chattr")]
  applet {
    name: "chattr",
    main: "chattr",
    entrypoint: Entrypoint::CStyle(crate::e2fsprogs::chattr::chattr_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/chattr"),
  },
  #[cfg(feature = "chgrp")]
  applet {
    name: "chgrp",
    main: "chgrp",
    entrypoint: Entrypoint::CStyle(crate::coreutils::chgrp::chgrp_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/chgrp"),
  },
  #[cfg(feature = "chmod")]
  applet {
    name: "chmod",
    main: "chmod",
    entrypoint: Entrypoint::CStyle(crate::coreutils::chmod::chmod_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/chmod"),
  },
  #[cfg(feature = "chown")]
  applet {
    name: "chown",
    main: "chown",
    entrypoint: Entrypoint::CStyle(crate::coreutils::chown::chown_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/chown"),
  },
  #[cfg(feature = "chpasswd")]
  applet {
    name: "chpasswd",
    main: "chpasswd",
    entrypoint: Entrypoint::CStyle(crate::loginutils::chpasswd::chpasswd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/chpasswd"),
  },
  #[cfg(feature = "chpst")]
  applet {
    name: "chpst",
    main: "chpst",
    entrypoint: Entrypoint::CStyle(crate::runit::chpst::chpst_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/chpst"),
  },
  #[cfg(feature = "chroot")]
  applet {
    name: "chroot",
    main: "chroot",
    entrypoint: Entrypoint::CStyle(crate::coreutils::chroot::chroot_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/chroot"),
  },
  #[cfg(feature = "chrt")]
  applet {
    name: "chrt",
    main: "chrt",
    entrypoint: Entrypoint::SafeStyle(crate::modern::chrt::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/chrt"),
  },
  #[cfg(feature = "chvt")]
  applet {
    name: "chvt",
    main: "chvt",
    entrypoint: Entrypoint::CStyle(crate::console_tools::chvt::chvt_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/chvt"),
  },
  #[cfg(feature = "cksum")]
  applet {
    name: "cksum",
    main: "cksum",
    entrypoint: Entrypoint::CStyle(crate::coreutils::cksum::cksum_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/cksum"),
  },
  #[cfg(feature = "clear")]
  applet {
    name: "clear",
    main: "clear",
    entrypoint: Entrypoint::CStyle(crate::console_tools::clear::clear_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/clear"),
  },
  #[cfg(feature = "cmp")]
  applet {
    name: "cmp",
    main: "cmp",
    entrypoint: Entrypoint::CStyle(crate::editors::cmp::cmp_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/cmp"),
  },
  #[cfg(feature = "comm")]
  applet {
    name: "comm",
    main: "comm",
    entrypoint: Entrypoint::CStyle(crate::coreutils::comm::comm_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/comm"),
  },
  #[cfg(feature = "conspy")]
  applet {
    name: "conspy",
    main: "conspy",
    entrypoint: Entrypoint::CStyle(crate::miscutils::conspy::conspy_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/conspy"),
  },
  #[cfg(feature = "cp")]
  applet {
    name: "cp",
    main: "cp",
    entrypoint: Entrypoint::CStyle(crate::coreutils::cp::cp_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/cp"),
  },
  #[cfg(feature = "cpio")]
  applet {
    name: "cpio",
    main: "cpio",
    entrypoint: Entrypoint::CStyle(crate::archival::cpio::cpio_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/cpio"),
  },
  #[cfg(feature = "crond")]
  applet {
    name: "crond",
    main: "crond",
    entrypoint: Entrypoint::CStyle(crate::miscutils::crond::crond_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/crond"),
  },
  #[cfg(feature = "crontab")]
  applet {
    name: "crontab",
    main: "crontab",
    entrypoint: Entrypoint::CStyle(crate::miscutils::crontab::crontab_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/crontab"),
  },
  #[cfg(feature = "cryptpw")]
  applet {
    name: "cryptpw",
    main: "cryptpw",
    entrypoint: Entrypoint::CStyle(crate::loginutils::cryptpw::cryptpw_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/cryptpw"),
  },
  #[cfg(feature = "cttyhack")]
  applet {
    name: "cttyhack",
    main: "cttyhack",
    entrypoint: Entrypoint::CStyle(crate::shell::cttyhack::cttyhack_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/cttyhack"),
  },
  #[cfg(feature = "cut")]
  applet {
    name: "cut",
    main: "cut",
    entrypoint: Entrypoint::CStyle(crate::coreutils::cut::cut_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/cut"),
  },
  #[cfg(feature = "date")]
  applet {
    name: "date",
    main: "date",
    entrypoint: Entrypoint::CStyle(crate::coreutils::date::date_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/date"),
  },
  #[cfg(feature = "dc")]
  applet {
    name: "dc",
    main: "dc",
    entrypoint: Entrypoint::CStyle(crate::miscutils::bc::dc_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/dc"),
  },
  #[cfg(feature = "dd")]
  applet {
    name: "dd",
    main: "dd",
    entrypoint: Entrypoint::CStyle(crate::coreutils::dd::dd_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/dd"),
  },
  #[cfg(feature = "deallocvt")]
  applet {
    name: "deallocvt",
    main: "deallocvt",
    entrypoint: Entrypoint::CStyle(crate::console_tools::deallocvt::deallocvt_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/deallocvt"),
  },
  #[cfg(feature = "delgroup")]
  applet {
    name: "delgroup",
    main: "deluser",
    entrypoint: Entrypoint::CStyle(crate::loginutils::deluser::deluser_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/delgroup"),
  },
  #[cfg(feature = "deluser")]
  applet {
    name: "deluser",
    main: "deluser",
    entrypoint: Entrypoint::CStyle(crate::loginutils::deluser::deluser_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/deluser"),
  },
  #[cfg(feature = "depmod")]
  applet {
    name: "depmod",
    main: "modprobe",
    entrypoint: Entrypoint::CStyle(crate::modutils::modprobe_small::modprobe_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/depmod"),
  },
  #[cfg(feature = "devmem")]
  applet {
    name: "devmem",
    main: "devmem",
    entrypoint: Entrypoint::CStyle(crate::miscutils::devmem::devmem_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/devmem"),
  },
  #[cfg(feature = "df")]
  applet {
    name: "df",
    main: "df",
    entrypoint: Entrypoint::CStyle(crate::coreutils::df::df_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/df"),
  },
  #[cfg(feature = "dhcprelay")]
  applet {
    name: "dhcprelay",
    main: "dhcprelay",
    entrypoint: Entrypoint::CStyle(crate::networking::udhcp::dhcprelay::dhcprelay_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/dhcprelay"),
  },
  #[cfg(feature = "diff")]
  applet {
    name: "diff",
    main: "diff",
    entrypoint: Entrypoint::CStyle(crate::editors::diff::diff_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/diff"),
  },
  #[cfg(feature = "dirname")]
  applet {
    name: "dirname",
    main: "dirname",
    entrypoint: Entrypoint::CStyle(crate::coreutils::dirname::dirname_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/dirname"),
  },
  #[cfg(feature = "dmesg")]
  applet {
    name: "dmesg",
    main: "dmesg",
    entrypoint: Entrypoint::CStyle(crate::util_linux::dmesg::dmesg_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/dmesg"),
  },
  #[cfg(feature = "dnsd")]
  applet {
    name: "dnsd",
    main: "dnsd",
    entrypoint: Entrypoint::CStyle(crate::networking::dnsd::dnsd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/dnsd"),
  },
  #[cfg(feature = "dnsdomainname")]
  applet {
    name: "dnsdomainname",
    main: "hostname",
    entrypoint: Entrypoint::CStyle(crate::networking::hostname::hostname_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/dnsdomainname"),
  },
  #[cfg(feature = "dos2unix")]
  applet {
    name: "dos2unix",
    main: "dos2unix",
    entrypoint: Entrypoint::CStyle(crate::coreutils::dos2unix::dos2unix_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/dos2unix"),
  },
  #[cfg(feature = "dpkg")]
  applet {
    name: "dpkg",
    main: "dpkg",
    entrypoint: Entrypoint::CStyle(crate::archival::dpkg_deb::dpkg_deb_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/dpkg"),
  },
  #[cfg(feature = "dpkg-deb")]
  applet {
    name: "dpkg-deb",
    main: "dpkg_deb",
    entrypoint: Entrypoint::CStyle(crate::archival::dpkg::dpkg_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/dpkg-deb"),
  },
  #[cfg(feature = "du")]
  applet {
    name: "du",
    main: "du",
    entrypoint: Entrypoint::CStyle(crate::coreutils::du::du_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/du"),
  },
  #[cfg(feature = "dumpkmap")]
  applet {
    name: "dumpkmap",
    main: "dumpkmap",
    entrypoint: Entrypoint::CStyle(crate::console_tools::dumpkmap::dumpkmap_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/dumpkmap"),
  },
  #[cfg(feature = "dumpleases")]
  applet {
    name: "dumpleases",
    main: "dumpleases",
    entrypoint: Entrypoint::CStyle(crate::networking::udhcp::dumpleases::dumpleases_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/dumpleases"),
  },
  #[cfg(feature = "echo")]
  applet {
    name: "echo",
    main: "echo",
    entrypoint: Entrypoint::CStyle(crate::coreutils::echo::echo_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/echo"),
  },
  #[cfg(feature = "ed")]
  applet {
    name: "ed",
    main: "ed",
    entrypoint: Entrypoint::CStyle(crate::editors::ed::ed_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/ed"),
  },
  #[cfg(feature = "egrep")]
  applet {
    name: "egrep",
    main: "grep",
    entrypoint: Entrypoint::CStyle(crate::findutils::grep::grep_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/egrep"),
  },
  #[cfg(feature = "eject")]
  applet {
    name: "eject",
    main: "eject",
    entrypoint: Entrypoint::CStyle(crate::util_linux::eject::eject_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/eject"),
  },
  #[cfg(feature = "env")]
  applet {
    name: "env",
    main: "env",
    entrypoint: Entrypoint::CStyle(crate::coreutils::env::env_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/env"),
  },
  #[cfg(feature = "envdir")]
  applet {
    name: "envdir",
    main: "chpst",
    entrypoint: Entrypoint::CStyle(crate::runit::chpst::chpst_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/envdir"),
  },
  #[cfg(feature = "envuidgid")]
  applet {
    name: "envuidgid",
    main: "chpst",
    entrypoint: Entrypoint::CStyle(crate::runit::chpst::chpst_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/envuidgid"),
  },
  #[cfg(feature = "ether-wake")]
  applet {
    name: "ether-wake",
    main: "ether_wake",
    entrypoint: Entrypoint::CStyle(crate::networking::ether_wake::ether_wake_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ether-wake"),
  },
  #[cfg(feature = "expand")]
  applet {
    name: "expand",
    main: "expand",
    entrypoint: Entrypoint::CStyle(crate::coreutils::expand::expand_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/expand"),
  },
  #[cfg(feature = "expr")]
  applet {
    name: "expr",
    main: "expr",
    entrypoint: Entrypoint::CStyle(crate::coreutils::expr::expr_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/expr"),
  },
  #[cfg(feature = "factor")]
  applet {
    name: "factor",
    main: "factor",
    entrypoint: Entrypoint::CStyle(crate::coreutils::factor::factor_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/factor"),
  },
  #[cfg(feature = "fakeidentd")]
  applet {
    name: "fakeidentd",
    main: "fakeidentd",
    entrypoint: Entrypoint::CStyle(crate::networking::isrv_identd::fakeidentd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/fakeidentd"),
  },
  #[cfg(feature = "fallocate")]
  applet {
    name: "fallocate",
    main: "fallocate",
    entrypoint: Entrypoint::CStyle(crate::util_linux::fallocate::fallocate_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/fallocate"),
  },
  #[cfg(feature = "false")]
  applet {
    name: "false",
    main: "false",
    entrypoint: Entrypoint::SafeStyle(crate::coreutils::r#false::false_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/false"),
  },
  #[cfg(feature = "fatattr")]
  applet {
    name: "fatattr",
    main: "fatattr",
    entrypoint: Entrypoint::CStyle(crate::util_linux::fatattr::fatattr_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/fatattr"),
  },
  #[cfg(feature = "fbset")]
  applet {
    name: "fbset",
    main: "fbset",
    entrypoint: Entrypoint::CStyle(crate::util_linux::fbset::fbset_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/fbset"),
  },
  #[cfg(feature = "fbsplash")]
  applet {
    name: "fbsplash",
    main: "fbsplash",
    entrypoint: Entrypoint::CStyle(crate::miscutils::fbsplash::fbsplash_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/fbsplash"),
  },
  #[cfg(feature = "fdflush")]
  applet {
    name: "fdflush",
    main: "freeramdisk",
    entrypoint: Entrypoint::CStyle(crate::util_linux::freeramdisk::freeramdisk_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/fdflush"),
  },
  #[cfg(feature = "fdformat")]
  applet {
    name: "fdformat",
    main: "fdformat",
    entrypoint: Entrypoint::CStyle(crate::util_linux::fdformat::fdformat_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/fdformat"),
  },
  #[cfg(feature = "fdisk")]
  applet {
    name: "fdisk",
    main: "fdisk",
    entrypoint: Entrypoint::CStyle(crate::util_linux::fdisk::fdisk_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/fdisk"),
  },
  #[cfg(feature = "fgconsole")]
  applet {
    name: "fgconsole",
    main: "fgconsole",
    entrypoint: Entrypoint::CStyle(crate::console_tools::fgconsole::fgconsole_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/fgconsole"),
  },
  #[cfg(feature = "fgrep")]
  applet {
    name: "fgrep",
    main: "grep",
    entrypoint: Entrypoint::CStyle(crate::findutils::grep::grep_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/fgrep"),
  },
  #[cfg(all(feature = "find", feature = "modern-find"))]
  applet {
    name: "find",
    main: "find",
    entrypoint: Entrypoint::SafeStyle(crate::modern::find::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/find"),
  },
  #[cfg(all(feature = "find", not(feature = "modern-find")))]
  applet {
    name: "find",
    main: "find",
    entrypoint: Entrypoint::CStyle(crate::findutils::find::find_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/find"),
  },
  #[cfg(feature = "findfs")]
  applet {
    name: "findfs",
    main: "findfs",
    entrypoint: Entrypoint::CStyle(crate::util_linux::findfs::findfs_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/findfs"),
  },
  #[cfg(feature = "flock")]
  applet {
    name: "flock",
    main: "flock",
    entrypoint: Entrypoint::SafeStyle(crate::modern::flock::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/flock"),
  },
  #[cfg(feature = "fold")]
  applet {
    name: "fold",
    main: "fold",
    entrypoint: Entrypoint::CStyle(crate::coreutils::fold::fold_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/fold"),
  },
  #[cfg(feature = "free")]
  applet {
    name: "free",
    main: "free",
    entrypoint: Entrypoint::CStyle(crate::procps::free::free_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/free"),
  },
  #[cfg(feature = "freeramdisk")]
  applet {
    name: "freeramdisk",
    main: "freeramdisk",
    entrypoint: Entrypoint::CStyle(crate::util_linux::freeramdisk::freeramdisk_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/freeramdisk"),
  },
  #[cfg(feature = "fsck")]
  applet {
    name: "fsck",
    main: "fsck",
    entrypoint: Entrypoint::CStyle(crate::util_linux::fsck_minix::fsck_minix_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/fsck"),
  },
  #[cfg(feature = "fsck_minix")]
  applet {
    name: "fsck.minix",
    main: "fsck_minix",
    entrypoint: Entrypoint::CStyle(crate::e2fsprogs::fsck::fsck_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/fsck.minix"),
  },
  #[cfg(feature = "fsfreeze")]
  applet {
    name: "fsfreeze",
    main: "fsfreeze",
    entrypoint: Entrypoint::CStyle(crate::util_linux::fsfreeze::fsfreeze_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/fsfreeze"),
  },
  #[cfg(feature = "fstrim")]
  applet {
    name: "fstrim",
    main: "fstrim",
    entrypoint: Entrypoint::CStyle(crate::util_linux::fstrim::fstrim_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/fstrim"),
  },
  #[cfg(feature = "fsync")]
  applet {
    name: "fsync",
    main: "fsync",
    entrypoint: Entrypoint::CStyle(crate::coreutils::sync::fsync_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/fsync"),
  },
  #[cfg(feature = "ftpd")]
  applet {
    name: "ftpd",
    main: "ftpd",
    entrypoint: Entrypoint::CStyle(crate::networking::ftpd::ftpd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ftpd"),
  },
  #[cfg(feature = "ftpget")]
  applet {
    name: "ftpget",
    main: "ftpgetput",
    entrypoint: Entrypoint::CStyle(crate::networking::ftpgetput::ftpgetput_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/ftpget"),
  },
  #[cfg(feature = "ftpput")]
  applet {
    name: "ftpput",
    main: "ftpgetput",
    entrypoint: Entrypoint::CStyle(crate::networking::ftpgetput::ftpgetput_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/ftpput"),
  },
  #[cfg(feature = "fuser")]
  applet {
    name: "fuser",
    main: "fuser",
    entrypoint: Entrypoint::CStyle(crate::procps::fuser::fuser_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/fuser"),
  },
  #[cfg(feature = "getopt")]
  applet {
    name: "getopt",
    main: "getopt",
    entrypoint: Entrypoint::CStyle(crate::util_linux::getopt::getopt_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/getopt"),
  },
  #[cfg(feature = "getty")]
  applet {
    name: "getty",
    main: "getty",
    entrypoint: Entrypoint::CStyle(crate::loginutils::getty::getty_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/getty"),
  },
  #[cfg(feature = "grep")]
  applet {
    name: "grep",
    main: "grep",
    entrypoint: Entrypoint::CStyle(crate::findutils::grep::grep_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/grep"),
  },
  #[cfg(feature = "groups")]
  applet {
    name: "groups",
    main: "id",
    entrypoint: Entrypoint::CStyle(crate::coreutils::id::id_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/groups"),
  },
  #[cfg(feature = "gunzip")]
  applet {
    name: "gunzip",
    main: "gunzip",
    entrypoint: Entrypoint::CStyle(crate::archival::bbunzip::gunzip_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/gunzip"),
  },
  #[cfg(feature = "gzip")]
  applet {
    name: "gzip",
    main: "gzip",
    entrypoint: Entrypoint::CStyle(crate::archival::gzip::gzip_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/gzip"),
  },
  #[cfg(feature = "halt")]
  applet {
    name: "halt",
    main: "halt",
    entrypoint: Entrypoint::CStyle(crate::init::halt::halt_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/halt"),
  },
  #[cfg(feature = "hd")]
  applet {
    name: "hd",
    main: "hexdump",
    entrypoint: Entrypoint::CStyle(crate::util_linux::hexdump::hexdump_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/hd"),
  },
  #[cfg(feature = "hdparm")]
  applet {
    name: "hdparm",
    main: "hdparm",
    entrypoint: Entrypoint::CStyle(crate::miscutils::hdparm::hdparm_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/hdparm"),
  },
  #[cfg(feature = "head")]
  applet {
    name: "head",
    main: "head",
    entrypoint: Entrypoint::CStyle(crate::coreutils::head::head_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/head"),
  },
  #[cfg(feature = "hexdump")]
  applet {
    name: "hexdump",
    main: "hexdump",
    entrypoint: Entrypoint::CStyle(crate::util_linux::hexdump::hexdump_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/hexdump"),
  },
  #[cfg(feature = "hexedit")]
  applet {
    name: "hexedit",
    main: "hexedit",
    entrypoint: Entrypoint::CStyle(crate::miscutils::hexedit::hexedit_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/hexedit"),
  },
  #[cfg(all(feature = "hostid", not(feature = "modern-hostid")))]
  applet {
    name: "hostid",
    main: "hostid",
    entrypoint: Entrypoint::CStyle(crate::coreutils::hostid::hostid_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/hostid"),
  },
  #[cfg(feature = "hostname")]
  applet {
    name: "hostname",
    main: "hostname",
    entrypoint: Entrypoint::CStyle(crate::networking::hostname::hostname_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/hostname"),
  },
  #[cfg(feature = "httpd")]
  applet {
    name: "httpd",
    main: "httpd",
    entrypoint: Entrypoint::CStyle(crate::networking::httpd::httpd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/httpd"),
  },
  #[cfg(feature = "hush")]
  applet {
    name: "hush",
    main: "hush",
    entrypoint: Entrypoint::CStyle(crate::shell::hush::hush_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/hush"),
  },
  #[cfg(feature = "hwclock")]
  applet {
    name: "hwclock",
    main: "hwclock",
    entrypoint: Entrypoint::CStyle(crate::util_linux::hwclock::hwclock_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/hwclock"),
  },
  #[cfg(feature = "i2cdetect")]
  applet {
    name: "i2cdetect",
    main: "i2cdetect",
    entrypoint: Entrypoint::CStyle(crate::miscutils::i2c_tools::i2cdetect_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/i2cdetect"),
  },
  #[cfg(feature = "i2cdump")]
  applet {
    name: "i2cdump",
    main: "i2cdump",
    entrypoint: Entrypoint::CStyle(crate::miscutils::i2c_tools::i2cdump_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/i2cdump"),
  },
  #[cfg(feature = "i2cget")]
  applet {
    name: "i2cget",
    main: "i2cget",
    entrypoint: Entrypoint::CStyle(crate::miscutils::i2c_tools::i2cget_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/i2cget"),
  },
  #[cfg(feature = "i2cset")]
  applet {
    name: "i2cset",
    main: "i2cset",
    entrypoint: Entrypoint::CStyle(crate::miscutils::i2c_tools::i2cset_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/i2cset"),
  },
  #[cfg(feature = "i2ctransfer")]
  applet {
    name: "i2ctransfer",
    main: "i2ctransfer",
    entrypoint: Entrypoint::CStyle(crate::miscutils::i2c_tools::i2ctransfer_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/i2ctransfer"),
  },
  #[cfg(feature = "id")]
  applet {
    name: "id",
    main: "id",
    entrypoint: Entrypoint::CStyle(crate::coreutils::id::id_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/id"),
  },
  #[cfg(feature = "ifconfig")]
  applet {
    name: "ifconfig",
    main: "ifconfig",
    entrypoint: Entrypoint::SafeStyle(crate::modern::ifconfig::run_and_exit),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/ifconfig"),
  },
  #[cfg(feature = "ifdown")]
  applet {
    name: "ifdown",
    main: "ifupdown",
    entrypoint: Entrypoint::CStyle(crate::networking::ifupdown::ifupdown_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/ifdown"),
  },
  #[cfg(feature = "ifenslave")]
  applet {
    name: "ifenslave",
    main: "ifenslave",
    entrypoint: Entrypoint::CStyle(crate::networking::ifenslave::ifenslave_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/ifenslave"),
  },
  #[cfg(feature = "ifplugd")]
  applet {
    name: "ifplugd",
    main: "ifplugd",
    entrypoint: Entrypoint::CStyle(crate::networking::ifplugd::ifplugd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ifplugd"),
  },
  #[cfg(feature = "ifup")]
  applet {
    name: "ifup",
    main: "ifupdown",
    entrypoint: Entrypoint::CStyle(crate::networking::ifupdown::ifupdown_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/ifup"),
  },
  #[cfg(feature = "inetd")]
  applet {
    name: "inetd",
    main: "inetd",
    entrypoint: Entrypoint::CStyle(crate::networking::inetd::inetd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/inetd"),
  },
  #[cfg(feature = "init")]
  applet {
    name: "init",
    main: "init",
    entrypoint: Entrypoint::SafeStyle(crate::modern::init::run_and_exit),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/init"),
  },
  #[cfg(feature = "insmod")]
  applet {
    name: "insmod",
    main: "modprobe",
    entrypoint: Entrypoint::CStyle(crate::modutils::modprobe_small::modprobe_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/insmod"),
  },
  #[cfg(feature = "install")]
  applet {
    name: "install",
    main: "install",
    entrypoint: Entrypoint::CStyle(crate::coreutils::install::install_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/install"),
  },
  #[cfg(feature = "ionice")]
  applet {
    name: "ionice",
    main: "ionice",
    entrypoint: Entrypoint::SafeStyle(crate::modern::ionice::run_and_exit),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/ionice"),
  },
  #[cfg(feature = "iostat")]
  applet {
    name: "iostat",
    main: "iostat",
    entrypoint: Entrypoint::CStyle(crate::procps::iostat::iostat_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/iostat"),
  },
  #[cfg(feature = "ip")]
  applet {
    name: "ip",
    main: "ip",
    entrypoint: Entrypoint::CStyle(crate::networking::ip::ip_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/ip"),
  },
  #[cfg(feature = "ipaddr")]
  applet {
    name: "ipaddr",
    main: "ipaddr",
    entrypoint: Entrypoint::CStyle(crate::networking::ip::ipaddr_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/ipaddr"),
  },
  #[cfg(feature = "ipcalc")]
  applet {
    name: "ipcalc",
    main: "ipcalc",
    entrypoint: Entrypoint::CStyle(crate::networking::ipcalc::ipcalc_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/ipcalc"),
  },
  #[cfg(feature = "ipcrm")]
  applet {
    name: "ipcrm",
    main: "ipcrm",
    entrypoint: Entrypoint::CStyle(crate::util_linux::ipcrm::ipcrm_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/ipcrm"),
  },
  #[cfg(feature = "ipcs")]
  applet {
    name: "ipcs",
    main: "ipcs",
    entrypoint: Entrypoint::CStyle(crate::util_linux::ipcs::ipcs_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/ipcs"),
  },
  #[cfg(feature = "iplink")]
  applet {
    name: "iplink",
    main: "iplink",
    entrypoint: Entrypoint::CStyle(crate::networking::ip::iplink_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/iplink"),
  },
  #[cfg(feature = "ipneigh")]
  applet {
    name: "ipneigh",
    main: "ipneigh",
    entrypoint: Entrypoint::CStyle(crate::networking::ip::ipneigh_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/ipneigh"),
  },
  #[cfg(feature = "iproute")]
  applet {
    name: "iproute",
    main: "iproute",
    entrypoint: Entrypoint::CStyle(crate::networking::ip::iproute_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/iproute"),
  },
  #[cfg(feature = "iprule")]
  applet {
    name: "iprule",
    main: "iprule",
    entrypoint: Entrypoint::CStyle(crate::networking::ip::iprule_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/iprule"),
  },
  #[cfg(feature = "iptunnel")]
  applet {
    name: "iptunnel",
    main: "iptunnel",
    entrypoint: Entrypoint::CStyle(crate::networking::ip::iptunnel_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/iptunnel"),
  },
  #[cfg(feature = "kbd_mode")]
  applet {
    name: "kbd_mode",
    main: "kbd_mode",
    entrypoint: Entrypoint::CStyle(crate::console_tools::kbd_mode::kbd_mode_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/kbd_mode"),
  },
  #[cfg(feature = "kill")]
  applet {
    name: "kill",
    main: "kill",
    entrypoint: Entrypoint::CStyle(crate::procps::kill::kill_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/kill"),
  },
  #[cfg(feature = "killall")]
  applet {
    name: "killall",
    main: "kill",
    entrypoint: Entrypoint::CStyle(crate::procps::kill::kill_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/killall"),
  },
  #[cfg(feature = "killall5")]
  applet {
    name: "killall5",
    main: "kill",
    entrypoint: Entrypoint::CStyle(crate::procps::kill::kill_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/killall5"),
  },
  #[cfg(feature = "klogd")]
  applet {
    name: "klogd",
    main: "klogd",
    entrypoint: Entrypoint::CStyle(crate::sysklogd::klogd::klogd_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/klogd"),
  },
  #[cfg(feature = "last")]
  applet {
    name: "last",
    main: "last",
    entrypoint: Entrypoint::CStyle(crate::util_linux::last_fancy::last_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/last"),
  },
  #[cfg(feature = "less")]
  applet {
    name: "less",
    main: "less",
    entrypoint: Entrypoint::CStyle(crate::miscutils::less::less_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/less"),
  },
  #[cfg(feature = "link")]
  applet {
    name: "link",
    main: "link",
    entrypoint: Entrypoint::CStyle(crate::coreutils::link::link_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/link"),
  },
  #[cfg(feature = "linux32")]
  applet {
    name: "linux32",
    main: "setarch",
    entrypoint: Entrypoint::CStyle(crate::util_linux::setarch::setarch_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/linux32"),
  },
  #[cfg(feature = "linux64")]
  applet {
    name: "linux64",
    main: "setarch",
    entrypoint: Entrypoint::CStyle(crate::util_linux::setarch::setarch_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/linux64"),
  },
  #[cfg(feature = "linuxrc")]
  applet {
    name: "linuxrc",
    main: "init",
    entrypoint: Entrypoint::SafeStyle(crate::modern::init::run_and_exit),
    install_loc: InstallLoc::DIR_ROOT,
    usage: std::include_str!("../usage/linuxrc"),
  },
  #[cfg(feature = "ln")]
  applet {
    name: "ln",
    main: "ln",
    entrypoint: Entrypoint::CStyle(crate::coreutils::ln::ln_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/ln"),
  },
  #[cfg(feature = "loadfont")]
  applet {
    name: "loadfont",
    main: "loadfont",
    entrypoint: Entrypoint::CStyle(crate::console_tools::loadfont::loadfont_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/loadfont"),
  },
  #[cfg(feature = "loadkmap")]
  applet {
    name: "loadkmap",
    main: "loadkmap",
    entrypoint: Entrypoint::CStyle(crate::console_tools::loadkmap::loadkmap_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/loadkmap"),
  },
  #[cfg(feature = "logger")]
  applet {
    name: "logger",
    main: "logger",
    entrypoint: Entrypoint::CStyle(crate::sysklogd::syslogd_and_logger::logger_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/logger"),
  },
  #[cfg(feature = "login")]
  applet {
    name: "login",
    main: "login",
    entrypoint: Entrypoint::CStyle(crate::loginutils::login::login_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/login"),
  },
  #[cfg(feature = "logname")]
  applet {
    name: "logname",
    main: "logname",
    entrypoint: Entrypoint::CStyle(crate::coreutils::logname::logname_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/logname"),
  },
  #[cfg(feature = "logread")]
  applet {
    name: "logread",
    main: "logread",
    entrypoint: Entrypoint::CStyle(crate::sysklogd::logread::logread_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/logread"),
  },
  #[cfg(feature = "losetup")]
  applet {
    name: "losetup",
    main: "losetup",
    entrypoint: Entrypoint::CStyle(crate::util_linux::losetup::losetup_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/losetup"),
  },
  #[cfg(feature = "lpd")]
  applet {
    name: "lpd",
    main: "lpd",
    entrypoint: Entrypoint::CStyle(crate::printutils::lpd::lpd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/lpd"),
  },
  #[cfg(feature = "lpq")]
  applet {
    name: "lpq",
    main: "lpqr",
    entrypoint: Entrypoint::CStyle(crate::printutils::lpr::lpqr_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/lpq"),
  },
  #[cfg(feature = "lpr")]
  applet {
    name: "lpr",
    main: "lpqr",
    entrypoint: Entrypoint::CStyle(crate::printutils::lpr::lpqr_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/lpr"),
  },
  #[cfg(feature = "ls")]
  applet {
    name: "ls",
    main: "ls",
    entrypoint: Entrypoint::CStyle(crate::coreutils::ls::ls_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/ls"),
  },
  #[cfg(feature = "lsattr")]
  applet {
    name: "lsattr",
    main: "lsattr",
    entrypoint: Entrypoint::CStyle(crate::e2fsprogs::lsattr::lsattr_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/lsattr"),
  },
  #[cfg(feature = "lsmod")]
  applet {
    name: "lsmod",
    main: "lsmod",
    entrypoint: Entrypoint::CStyle(crate::modutils::modprobe_small::lsmod_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/lsmod"),
  },
  #[cfg(feature = "lsof")]
  applet {
    name: "lsof",
    main: "lsof",
    entrypoint: Entrypoint::CStyle(crate::procps::lsof::lsof_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/lsof"),
  },
  #[cfg(feature = "lspci")]
  applet {
    name: "lspci",
    main: "lspci",
    entrypoint: Entrypoint::CStyle(crate::util_linux::lspci::lspci_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/lspci"),
  },
  #[cfg(feature = "lsscsi")]
  applet {
    name: "lsscsi",
    main: "lsscsi",
    entrypoint: Entrypoint::CStyle(crate::miscutils::lsscsi::lsscsi_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/lsscsi"),
  },
  #[cfg(feature = "lsusb")]
  applet {
    name: "lsusb",
    main: "lsusb",
    entrypoint: Entrypoint::CStyle(crate::util_linux::lsusb::lsusb_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/lsusb"),
  },
  #[cfg(feature = "lzcat")]
  applet {
    name: "lzcat",
    main: "unlzma",
    entrypoint: Entrypoint::CStyle(crate::archival::bbunzip::unlzma_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/lzcat"),
  },
  #[cfg(feature = "lzma")]
  applet {
    name: "lzma",
    main: "unlzma",
    entrypoint: Entrypoint::CStyle(crate::archival::bbunzip::unlzma_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/lzma"),
  },
  #[cfg(feature = "lzop")]
  applet {
    name: "lzop",
    main: "lzop",
    entrypoint: Entrypoint::CStyle(crate::archival::lzop::lzop_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/lzop"),
  },
  #[cfg(feature = "makedevs")]
  applet {
    name: "makedevs",
    main: "makedevs",
    entrypoint: Entrypoint::CStyle(crate::miscutils::makedevs::makedevs_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/makedevs"),
  },
  #[cfg(feature = "makemime")]
  applet {
    name: "makemime",
    main: "makemime",
    entrypoint: Entrypoint::CStyle(crate::mailutils::makemime::makemime_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/makemime"),
  },
  #[cfg(feature = "man")]
  applet {
    name: "man",
    main: "man",
    entrypoint: Entrypoint::CStyle(crate::miscutils::man::man_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/man"),
  },
  #[cfg(feature = "md5sum")]
  applet {
    name: "md5sum",
    main: "hashsum",
    entrypoint: Entrypoint::SafeStyle(crate::modern::hashsum::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/md5sum"),
  },
  #[cfg(feature = "mdev")]
  applet {
    name: "mdev",
    main: "mdev",
    entrypoint: Entrypoint::CStyle(crate::util_linux::mdev::mdev_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/mdev"),
  },
  #[cfg(feature = "mesg")]
  applet {
    name: "mesg",
    main: "mesg",
    entrypoint: Entrypoint::CStyle(crate::util_linux::mesg::mesg_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/mesg"),
  },
  #[cfg(feature = "microcom")]
  applet {
    name: "microcom",
    main: "microcom",
    entrypoint: Entrypoint::CStyle(crate::miscutils::microcom::microcom_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/microcom"),
  },
  #[cfg(feature = "mkdir")]
  applet {
    name: "mkdir",
    main: "mkdir",
    entrypoint: Entrypoint::CStyle(crate::coreutils::mkdir::mkdir_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/mkdir"),
  },
  #[cfg(feature = "mkdosfs")]
  applet {
    name: "mkdosfs",
    main: "mkfs_vfat",
    entrypoint: Entrypoint::CStyle(crate::util_linux::mkfs_vfat::mkfs_vfat_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/mkdosfs"),
  },
  #[cfg(feature = "mke2fs")]
  applet {
    name: "mke2fs",
    main: "mkfs_ext2",
    entrypoint: Entrypoint::CStyle(crate::util_linux::mkfs_ext2::mkfs_ext2_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/mke2fs"),
  },
  #[cfg(feature = "mkfifo")]
  applet {
    name: "mkfifo",
    main: "mkfifo",
    entrypoint: Entrypoint::CStyle(crate::coreutils::mkfifo::mkfifo_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/mkfifo"),
  },
  #[cfg(feature = "mkfs_ext2")]
  applet {
    name: "mkfs.ext2",
    main: "mkfs_ext2",
    entrypoint: Entrypoint::CStyle(crate::util_linux::mkfs_ext2::mkfs_ext2_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/mkfs.ext2"),
  },
  #[cfg(feature = "mkfs_minix")]
  applet {
    name: "mkfs.minix",
    main: "mkfs_minix",
    entrypoint: Entrypoint::CStyle(crate::util_linux::mkfs_minix::mkfs_minix_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/mkfs.minix"),
  },
  #[cfg(feature = "mkfs_vfat")]
  applet {
    name: "mkfs.vfat",
    main: "mkfs_vfat",
    entrypoint: Entrypoint::CStyle(crate::util_linux::mkfs_vfat::mkfs_vfat_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/mkfs.vfat"),
  },
  #[cfg(feature = "mknod")]
  applet {
    name: "mknod",
    main: "mknod",
    entrypoint: Entrypoint::CStyle(crate::coreutils::mknod::mknod_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/mknod"),
  },
  #[cfg(feature = "mkpasswd")]
  applet {
    name: "mkpasswd",
    main: "cryptpw",
    entrypoint: Entrypoint::CStyle(crate::loginutils::cryptpw::cryptpw_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/mkpasswd"),
  },
  #[cfg(feature = "mkswap")]
  applet {
    name: "mkswap",
    main: "mkswap",
    entrypoint: Entrypoint::CStyle(crate::util_linux::mkswap::mkswap_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/mkswap"),
  },
  #[cfg(feature = "mktemp")]
  applet {
    name: "mktemp",
    main: "mktemp",
    entrypoint: Entrypoint::CStyle(crate::coreutils::mktemp::mktemp_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/mktemp"),
  },
  #[cfg(feature = "modinfo")]
  applet {
    name: "modinfo",
    main: "modinfo",
    entrypoint: Entrypoint::CStyle(crate::modutils::modinfo::modinfo_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/modinfo"),
  },
  #[cfg(feature = "modprobe")]
  applet {
    name: "modprobe",
    main: "modprobe",
    entrypoint: Entrypoint::CStyle(crate::modutils::modprobe_small::modprobe_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/modprobe"),
  },
  #[cfg(feature = "more")]
  applet {
    name: "more",
    main: "more",
    entrypoint: Entrypoint::CStyle(crate::util_linux::more::more_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/more"),
  },
  #[cfg(feature = "mount")]
  applet {
    name: "mount",
    main: "mount",
    entrypoint: Entrypoint::SafeStyle(crate::modern::mount::run_and_exit),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/mount"),
  },
  #[cfg(feature = "mountpoint")]
  applet {
    name: "mountpoint",
    main: "mountpoint",
    entrypoint: Entrypoint::SafeStyle(crate::modern::mountpoint::run_and_exit),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/mountpoint"),
  },
  #[cfg(feature = "mpstat")]
  applet {
    name: "mpstat",
    main: "mpstat",
    entrypoint: Entrypoint::CStyle(crate::procps::mpstat::mpstat_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/mpstat"),
  },
  #[cfg(feature = "mt")]
  applet {
    name: "mt",
    main: "mt",
    entrypoint: Entrypoint::CStyle(crate::miscutils::mt::mt_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/mt"),
  },
  #[cfg(feature = "mv")]
  applet {
    name: "mv",
    main: "mv",
    entrypoint: Entrypoint::CStyle(crate::coreutils::mv::mv_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/mv"),
  },
  #[cfg(feature = "nameif")]
  applet {
    name: "nameif",
    main: "nameif",
    entrypoint: Entrypoint::CStyle(crate::networking::nameif::nameif_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/nameif"),
  },
  #[cfg(feature = "nanddump")]
  applet {
    name: "nanddump",
    main: "nandwrite",
    entrypoint: Entrypoint::CStyle(crate::miscutils::nandwrite::nandwrite_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/nanddump"),
  },
  #[cfg(feature = "nandwrite")]
  applet {
    name: "nandwrite",
    main: "nandwrite",
    entrypoint: Entrypoint::CStyle(crate::miscutils::nandwrite::nandwrite_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/nandwrite"),
  },
  #[cfg(feature = "nbd-client")]
  applet {
    name: "nbd-client",
    main: "nbdclient",
    entrypoint: Entrypoint::CStyle(crate::networking::nbd_client::nbdclient_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/nbd-client"),
  },
  #[cfg(feature = "nc")]
  applet {
    name: "nc",
    main: "nc",
    entrypoint: Entrypoint::CStyle(crate::networking::nc::nc_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/nc"),
  },
  #[cfg(feature = "netstat")]
  applet {
    name: "netstat",
    main: "netstat",
    entrypoint: Entrypoint::CStyle(crate::networking::netstat::netstat_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/netstat"),
  },
  #[cfg(feature = "nice")]
  applet {
    name: "nice",
    main: "nice",
    entrypoint: Entrypoint::CStyle(crate::coreutils::nice::nice_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/nice"),
  },
  #[cfg(feature = "nl")]
  applet {
    name: "nl",
    main: "nl",
    entrypoint: Entrypoint::CStyle(crate::coreutils::nl::nl_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/nl"),
  },
  #[cfg(feature = "nmeter")]
  applet {
    name: "nmeter",
    main: "nmeter",
    entrypoint: Entrypoint::CStyle(crate::procps::nmeter::nmeter_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/nmeter"),
  },
  #[cfg(feature = "nohup")]
  applet {
    name: "nohup",
    main: "nohup",
    entrypoint: Entrypoint::CStyle(crate::coreutils::nohup::nohup_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/nohup"),
  },
  #[cfg(feature = "nproc")]
  applet {
    name: "nproc",
    main: "nproc",
    entrypoint: Entrypoint::CStyle(crate::coreutils::nproc::nproc_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/nproc"),
  },
  #[cfg(feature = "nsenter")]
  applet {
    name: "nsenter",
    main: "nsenter",
    entrypoint: Entrypoint::CStyle(crate::util_linux::nsenter::nsenter_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/nsenter"),
  },
  #[cfg(feature = "nslookup")]
  applet {
    name: "nslookup",
    main: "nslookup",
    entrypoint: Entrypoint::CStyle(crate::networking::nslookup::nslookup_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/nslookup"),
  },
  #[cfg(feature = "ntpd")]
  applet {
    name: "ntpd",
    main: "ntpd",
    entrypoint: Entrypoint::CStyle(crate::networking::ntpd::ntpd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ntpd"),
  },
  #[cfg(feature = "nuke")]
  applet {
    name: "nuke",
    main: "nuke",
    entrypoint: Entrypoint::CStyle(crate::klibc_utils::nuke::nuke_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/nuke"),
  },
  #[cfg(feature = "od")]
  applet {
    name: "od",
    main: "od",
    entrypoint: Entrypoint::CStyle(crate::coreutils::od::od_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/od"),
  },
  #[cfg(feature = "openvt")]
  applet {
    name: "openvt",
    main: "openvt",
    entrypoint: Entrypoint::CStyle(crate::console_tools::openvt::openvt_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/openvt"),
  },
  #[cfg(feature = "partprobe")]
  applet {
    name: "partprobe",
    main: "partprobe",
    entrypoint: Entrypoint::CStyle(crate::miscutils::partprobe::partprobe_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/partprobe"),
  },
  #[cfg(feature = "passwd")]
  applet {
    name: "passwd",
    main: "passwd",
    entrypoint: Entrypoint::CStyle(crate::loginutils::passwd::passwd_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/passwd"),
  },
  #[cfg(feature = "paste")]
  applet {
    name: "paste",
    main: "paste",
    entrypoint: Entrypoint::CStyle(crate::coreutils::paste::paste_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/paste"),
  },
  #[cfg(feature = "patch")]
  applet {
    name: "patch",
    main: "patch",
    entrypoint: Entrypoint::CStyle(crate::editors::patch::patch_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/patch"),
  },
  #[cfg(feature = "pgrep")]
  applet {
    name: "pgrep",
    main: "pgrep",
    entrypoint: Entrypoint::CStyle(crate::procps::pgrep::pgrep_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/pgrep"),
  },
  #[cfg(feature = "pidof")]
  applet {
    name: "pidof",
    main: "pidof",
    entrypoint: Entrypoint::CStyle(crate::procps::pidof::pidof_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/pidof"),
  },
  #[cfg(feature = "ping")]
  applet {
    name: "ping",
    main: "ping",
    entrypoint: Entrypoint::CStyle(crate::networking::ping::ping_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/ping"),
  },
  #[cfg(feature = "ping6")]
  applet {
    name: "ping6",
    main: "ping6",
    entrypoint: Entrypoint::CStyle(crate::networking::ping::ping6_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/ping6"),
  },
  #[cfg(feature = "pipe_progress")]
  applet {
    name: "pipe_progress",
    main: "pipe_progress",
    entrypoint: Entrypoint::CStyle(crate::debianutils::pipe_progress::pipe_progress_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/pipe_progress"),
  },
  #[cfg(feature = "pivot_root")]
  applet {
    name: "pivot_root",
    main: "pivot_root",
    entrypoint: Entrypoint::CStyle(crate::util_linux::pivot_root::pivot_root_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/pivot_root"),
  },
  #[cfg(feature = "pkill")]
  applet {
    name: "pkill",
    main: "pgrep",
    entrypoint: Entrypoint::CStyle(crate::procps::pgrep::pgrep_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/pkill"),
  },
  #[cfg(feature = "pmap")]
  applet {
    name: "pmap",
    main: "pmap",
    entrypoint: Entrypoint::CStyle(crate::procps::pmap::pmap_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/pmap"),
  },
  #[cfg(feature = "popmaildir")]
  applet {
    name: "popmaildir",
    main: "popmaildir",
    entrypoint: Entrypoint::CStyle(crate::mailutils::popmaildir::popmaildir_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/popmaildir"),
  },
  #[cfg(feature = "poweroff")]
  applet {
    name: "poweroff",
    main: "halt",
    entrypoint: Entrypoint::CStyle(crate::init::halt::halt_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/poweroff"),
  },
  #[cfg(feature = "powertop")]
  applet {
    name: "powertop",
    main: "powertop",
    entrypoint: Entrypoint::CStyle(crate::procps::powertop::powertop_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/powertop"),
  },
  #[cfg(feature = "printenv")]
  applet {
    name: "printenv",
    main: "printenv",
    entrypoint: Entrypoint::CStyle(crate::coreutils::printenv::printenv_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/printenv"),
  },
  #[cfg(feature = "printf")]
  applet {
    name: "printf",
    main: "printf",
    entrypoint: Entrypoint::CStyle(crate::coreutils::printf::printf_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/printf"),
  },
  #[cfg(feature = "ps")]
  applet {
    name: "ps",
    main: "ps",
    entrypoint: Entrypoint::CStyle(crate::procps::ps::ps_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/ps"),
  },
  #[cfg(feature = "pscan")]
  applet {
    name: "pscan",
    main: "pscan",
    entrypoint: Entrypoint::CStyle(crate::networking::pscan::pscan_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/pscan"),
  },
  #[cfg(feature = "pstree")]
  applet {
    name: "pstree",
    main: "pstree",
    entrypoint: Entrypoint::CStyle(crate::procps::pstree::pstree_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/pstree"),
  },
  #[cfg(feature = "pwd")]
  applet {
    name: "pwd",
    main: "pwd",
    entrypoint: Entrypoint::CStyle(crate::coreutils::pwd::pwd_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/pwd"),
  },
  #[cfg(feature = "pwdx")]
  applet {
    name: "pwdx",
    main: "pwdx",
    entrypoint: Entrypoint::CStyle(crate::procps::pwdx::pwdx_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/pwdx"),
  },
  #[cfg(feature = "raidautorun")]
  applet {
    name: "raidautorun",
    main: "raidautorun",
    entrypoint: Entrypoint::CStyle(crate::miscutils::raidautorun::raidautorun_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/raidautorun"),
  },
  #[cfg(feature = "rdate")]
  applet {
    name: "rdate",
    main: "rdate",
    entrypoint: Entrypoint::CStyle(crate::util_linux::rdate::rdate_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/rdate"),
  },
  #[cfg(feature = "rdev")]
  applet {
    name: "rdev",
    main: "rdev",
    entrypoint: Entrypoint::CStyle(crate::util_linux::rdev::rdev_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/rdev"),
  },
  #[cfg(feature = "readahead")]
  applet {
    name: "readahead",
    main: "readahead",
    entrypoint: Entrypoint::CStyle(crate::miscutils::readahead::readahead_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/readahead"),
  },
  #[cfg(feature = "readlink")]
  applet {
    name: "readlink",
    main: "readlink",
    entrypoint: Entrypoint::CStyle(crate::coreutils::readlink::readlink_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/readlink"),
  },
  #[cfg(feature = "readprofile")]
  applet {
    name: "readprofile",
    main: "readprofile",
    entrypoint: Entrypoint::CStyle(crate::util_linux::readprofile::readprofile_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/readprofile"),
  },
  #[cfg(feature = "realpath")]
  applet {
    name: "realpath",
    main: "realpath",
    entrypoint: Entrypoint::CStyle(crate::coreutils::realpath::realpath_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/realpath"),
  },
  #[cfg(feature = "reboot")]
  applet {
    name: "reboot",
    main: "halt",
    entrypoint: Entrypoint::CStyle(crate::init::halt::halt_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/reboot"),
  },
  #[cfg(feature = "reformime")]
  applet {
    name: "reformime",
    main: "reformime",
    entrypoint: Entrypoint::CStyle(crate::mailutils::reformime::reformime_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/reformime"),
  },
  #[cfg(feature = "remove-shell")]
  applet {
    name: "remove-shell",
    main: "add_remove_shell",
    entrypoint: Entrypoint::CStyle(crate::loginutils::add_remove_shell::add_remove_shell_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/remove-shell"),
  },
  #[cfg(feature = "renice")]
  applet {
    name: "renice",
    main: "renice",
    entrypoint: Entrypoint::CStyle(crate::util_linux::renice::renice_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/renice"),
  },
  #[cfg(feature = "reset")]
  applet {
    name: "reset",
    main: "reset",
    entrypoint: Entrypoint::CStyle(crate::console_tools::reset::reset_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/reset"),
  },
  #[cfg(feature = "resize")]
  applet {
    name: "resize",
    main: "resize",
    entrypoint: Entrypoint::CStyle(crate::console_tools::resize::resize_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/resize"),
  },
  #[cfg(feature = "resume")]
  applet {
    name: "resume",
    main: "resume",
    entrypoint: Entrypoint::CStyle(crate::klibc_utils::resume::resume_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/resume"),
  },
  #[cfg(feature = "rev")]
  applet {
    name: "rev",
    main: "rev",
    entrypoint: Entrypoint::CStyle(crate::util_linux::rev::rev_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/rev"),
  },
  #[cfg(feature = "rm")]
  applet {
    name: "rm",
    main: "rm",
    entrypoint: Entrypoint::CStyle(crate::coreutils::rm::rm_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/rm"),
  },
  #[cfg(feature = "rmdir")]
  applet {
    name: "rmdir",
    main: "rmdir",
    entrypoint: Entrypoint::CStyle(crate::coreutils::rmdir::rmdir_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/rmdir"),
  },
  #[cfg(feature = "rmmod")]
  applet {
    name: "rmmod",
    main: "modprobe",
    entrypoint: Entrypoint::CStyle(crate::modutils::modprobe_small::modprobe_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/rmmod"),
  },
  #[cfg(feature = "route")]
  applet {
    name: "route",
    main: "route",
    entrypoint: Entrypoint::CStyle(crate::networking::route::route_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/route"),
  },
  #[cfg(feature = "rpm")]
  applet {
    name: "rpm",
    main: "rpm",
    entrypoint: Entrypoint::CStyle(crate::archival::rpm::rpm_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/rpm"),
  },
  #[cfg(feature = "rpm2cpio")]
  applet {
    name: "rpm2cpio",
    main: "rpm2cpio",
    entrypoint: Entrypoint::CStyle(crate::archival::rpm::rpm2cpio_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/rpm2cpio"),
  },
  #[cfg(feature = "rtcwake")]
  applet {
    name: "rtcwake",
    main: "rtcwake",
    entrypoint: Entrypoint::CStyle(crate::util_linux::rtcwake::rtcwake_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/rtcwake"),
  },
  #[cfg(feature = "run-init")]
  applet {
    name: "run-init",
    main: "switch_root",
    entrypoint: Entrypoint::CStyle(crate::util_linux::switch_root::switch_root_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/run-init"),
  },
  #[cfg(feature = "run-parts")]
  applet {
    name: "run-parts",
    main: "run_parts",
    entrypoint: Entrypoint::CStyle(crate::debianutils::run_parts::run_parts_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/run-parts"),
  },
  #[cfg(feature = "runlevel")]
  applet {
    name: "runlevel",
    main: "runlevel",
    entrypoint: Entrypoint::CStyle(crate::miscutils::runlevel::runlevel_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/runlevel"),
  },
  #[cfg(feature = "runsv")]
  applet {
    name: "runsv",
    main: "runsv",
    entrypoint: Entrypoint::CStyle(crate::runit::runsv::runsv_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/runsv"),
  },
  #[cfg(feature = "runsvdir")]
  applet {
    name: "runsvdir",
    main: "runsvdir",
    entrypoint: Entrypoint::CStyle(crate::runit::runsvdir::runsvdir_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/runsvdir"),
  },
  #[cfg(feature = "rx")]
  applet {
    name: "rx",
    main: "rx",
    entrypoint: Entrypoint::CStyle(crate::miscutils::rx::rx_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/rx"),
  },
  #[cfg(feature = "script")]
  applet {
    name: "script",
    main: "script",
    entrypoint: Entrypoint::CStyle(crate::util_linux::script::script_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/script"),
  },
  #[cfg(feature = "scriptreplay")]
  applet {
    name: "scriptreplay",
    main: "scriptreplay",
    entrypoint: Entrypoint::CStyle(crate::util_linux::scriptreplay::scriptreplay_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/scriptreplay"),
  },
  #[cfg(feature = "sed")]
  applet {
    name: "sed",
    main: "sed",
    entrypoint: Entrypoint::CStyle(crate::editors::sed::sed_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/sed"),
  },
  #[cfg(feature = "sendmail")]
  applet {
    name: "sendmail",
    main: "sendmail",
    entrypoint: Entrypoint::CStyle(crate::mailutils::sendmail::sendmail_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/sendmail"),
  },
  #[cfg(feature = "seq")]
  applet {
    name: "seq",
    main: "seq",
    entrypoint: Entrypoint::CStyle(crate::coreutils::seq::seq_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/seq"),
  },
  #[cfg(feature = "setarch")]
  applet {
    name: "setarch",
    main: "setarch",
    entrypoint: Entrypoint::CStyle(crate::util_linux::setarch::setarch_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/setarch"),
  },
  #[cfg(feature = "setconsole")]
  applet {
    name: "setconsole",
    main: "setconsole",
    entrypoint: Entrypoint::CStyle(crate::console_tools::setconsole::setconsole_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/setconsole"),
  },
  #[cfg(feature = "setfattr")]
  applet {
    name: "setfattr",
    main: "setfattr",
    entrypoint: Entrypoint::CStyle(crate::miscutils::setfattr::setfattr_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/setfattr"),
  },
  #[cfg(feature = "setfont")]
  applet {
    name: "setfont",
    main: "setfont",
    entrypoint: Entrypoint::CStyle(crate::console_tools::loadfont::setfont_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/setfont"),
  },
  #[cfg(feature = "setkeycodes")]
  applet {
    name: "setkeycodes",
    main: "setkeycodes",
    entrypoint: Entrypoint::CStyle(crate::console_tools::setkeycodes::setkeycodes_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/setkeycodes"),
  },
  #[cfg(feature = "setlogcons")]
  applet {
    name: "setlogcons",
    main: "setlogcons",
    entrypoint: Entrypoint::CStyle(crate::console_tools::setlogcons::setlogcons_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/setlogcons"),
  },
  #[cfg(feature = "setpriv")]
  applet {
    name: "setpriv",
    main: "setpriv",
    entrypoint: Entrypoint::CStyle(crate::util_linux::setpriv::setpriv_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/setpriv"),
  },
  #[cfg(feature = "setserial")]
  applet {
    name: "setserial",
    main: "setserial",
    entrypoint: Entrypoint::CStyle(crate::miscutils::setserial::setserial_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/setserial"),
  },
  #[cfg(feature = "setsid")]
  applet {
    name: "setsid",
    main: "setsid",
    entrypoint: Entrypoint::SafeStyle(crate::modern::setsid::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/setsid"),
  },
  #[cfg(feature = "setuidgid")]
  applet {
    name: "setuidgid",
    main: "chpst",
    entrypoint: Entrypoint::CStyle(crate::runit::chpst::chpst_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/setuidgid"),
  },
  #[cfg(feature = "sh")]
  applet {
    name: "sh",
    main: "ash",
    entrypoint: Entrypoint::CStyle(crate::shell::ash::ash_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/sh"),
  },
  #[cfg(feature = "sha1sum")]
  applet {
    name: "sha1sum",
    main: "hashsum",
    entrypoint: Entrypoint::SafeStyle(crate::modern::hashsum::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/sha1sum"),
  },
  #[cfg(feature = "sha256sum")]
  applet {
    name: "sha256sum",
    main: "hashsum",
    entrypoint: Entrypoint::SafeStyle(crate::modern::hashsum::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/sha256sum"),
  },
  #[cfg(feature = "sha3sum")]
  applet {
    name: "sha3sum",
    main: "hashsum",
    entrypoint: Entrypoint::SafeStyle(crate::modern::hashsum::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/sha3sum"),
  },
  #[cfg(feature = "sha512sum")]
  applet {
    name: "sha512sum",
    main: "hashsum",
    entrypoint: Entrypoint::SafeStyle(crate::modern::hashsum::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/sha512sum"),
  },
  #[cfg(feature = "showkey")]
  applet {
    name: "showkey",
    main: "showkey",
    entrypoint: Entrypoint::CStyle(crate::console_tools::showkey::showkey_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/showkey"),
  },
  #[cfg(feature = "shred")]
  applet {
    name: "shred",
    main: "shred",
    entrypoint: Entrypoint::CStyle(crate::coreutils::shred::shred_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/shred"),
  },
  #[cfg(feature = "shuf")]
  applet {
    name: "shuf",
    main: "shuf",
    entrypoint: Entrypoint::CStyle(crate::coreutils::shuf::shuf_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/shuf"),
  },
  #[cfg(feature = "slattach")]
  applet {
    name: "slattach",
    main: "slattach",
    entrypoint: Entrypoint::CStyle(crate::networking::slattach::slattach_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/slattach"),
  },
  #[cfg(feature = "sleep")]
  applet {
    name: "sleep",
    main: "sleep",
    entrypoint: Entrypoint::CStyle(crate::coreutils::sleep::sleep_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/sleep"),
  },
  #[cfg(feature = "smemcap")]
  applet {
    name: "smemcap",
    main: "smemcap",
    entrypoint: Entrypoint::CStyle(crate::procps::smemcap::smemcap_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/smemcap"),
  },
  #[cfg(feature = "softlimit")]
  applet {
    name: "softlimit",
    main: "chpst",
    entrypoint: Entrypoint::CStyle(crate::runit::chpst::chpst_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/softlimit"),
  },
  #[cfg(feature = "sort")]
  applet {
    name: "sort",
    main: "sort",
    entrypoint: Entrypoint::CStyle(crate::coreutils::sort::sort_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/sort"),
  },
  #[cfg(feature = "spherepop")]
  applet {
    name: "spherepop",
    main: "spherepop",
    entrypoint: Entrypoint::SafeStyle(crate::modern::spherepop::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/spherepop"),
  },
  #[cfg(feature = "split")]
  applet {
    name: "split",
    main: "split",
    entrypoint: Entrypoint::CStyle(crate::coreutils::split::split_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/split"),
  },
  #[cfg(feature = "ssl_client")]
  applet {
    name: "ssl_client",
    main: "ssl_client",
    entrypoint: Entrypoint::CStyle(crate::networking::ssl_client::ssl_client_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/ssl_client"),
  },
  #[cfg(feature = "st")]
  applet {
    name: "st",
    main: "st",
    entrypoint: Entrypoint::SafeStyle(crate::modern::st::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/st"),
  },
  #[cfg(feature = "start-stop-daemon")]
  applet {
    name: "start-stop-daemon",
    main: "start_stop_daemon",
    entrypoint: Entrypoint::CStyle(crate::debianutils::start_stop_daemon::start_stop_daemon_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/start-stop-daemon"),
  },
  #[cfg(feature = "stat")]
  applet {
    name: "stat",
    main: "stat",
    entrypoint: Entrypoint::CStyle(crate::coreutils::stat::stat_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/stat"),
  },
  #[cfg(feature = "strings")]
  applet {
    name: "strings",
    main: "strings",
    entrypoint: Entrypoint::CStyle(crate::miscutils::strings::strings_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/strings"),
  },
  #[cfg(feature = "stty")]
  applet {
    name: "stty",
    main: "stty",
    entrypoint: Entrypoint::CStyle(crate::coreutils::stty::stty_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/stty"),
  },
  #[cfg(feature = "su")]
  applet {
    name: "su",
    main: "su",
    entrypoint: Entrypoint::CStyle(crate::loginutils::su::su_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/su"),
  },
  #[cfg(feature = "sulogin")]
  applet {
    name: "sulogin",
    main: "sulogin",
    entrypoint: Entrypoint::CStyle(crate::loginutils::sulogin::sulogin_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/sulogin"),
  },
  #[cfg(feature = "sum")]
  applet {
    name: "sum",
    main: "sum",
    entrypoint: Entrypoint::CStyle(crate::coreutils::sum::sum_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/sum"),
  },
  #[cfg(feature = "sv")]
  applet {
    name: "sv",
    main: "sv",
    entrypoint: Entrypoint::CStyle(crate::runit::sv::sv_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/sv"),
  },
  #[cfg(feature = "svc")]
  applet {
    name: "svc",
    main: "svc",
    entrypoint: Entrypoint::CStyle(crate::runit::sv::svc_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/svc"),
  },
  #[cfg(feature = "svlogd")]
  applet {
    name: "svlogd",
    main: "svlogd",
    entrypoint: Entrypoint::CStyle(crate::runit::svlogd::svlogd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/svlogd"),
  },
  #[cfg(feature = "svok")]
  applet {
    name: "svok",
    main: "svok",
    entrypoint: Entrypoint::CStyle(crate::runit::sv::svok_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/svok"),
  },
  #[cfg(feature = "swapoff")]
  applet {
    name: "swapoff",
    main: "swap_on_off",
    entrypoint: Entrypoint::CStyle(crate::util_linux::swaponoff::swap_on_off_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/swapoff"),
  },
  #[cfg(feature = "swapon")]
  applet {
    name: "swapon",
    main: "swap_on_off",
    entrypoint: Entrypoint::CStyle(crate::util_linux::swaponoff::swap_on_off_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/swapon"),
  },
  #[cfg(feature = "switch_root")]
  applet {
    name: "switch_root",
    main: "switch_root",
    entrypoint: Entrypoint::CStyle(crate::util_linux::switch_root::switch_root_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/switch_root"),
  },
  #[cfg(feature = "sync")]
  applet {
    name: "sync",
    main: "sync",
    entrypoint: Entrypoint::CStyle(crate::coreutils::sync::sync_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/sync"),
  },
  #[cfg(feature = "sysctl")]
  applet {
    name: "sysctl",
    main: "sysctl",
    entrypoint: Entrypoint::CStyle(crate::procps::sysctl::sysctl_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/sysctl"),
  },
  #[cfg(feature = "syslogd")]
  applet {
    name: "syslogd",
    main: "syslogd",
    entrypoint: Entrypoint::CStyle(crate::sysklogd::syslogd_and_logger::syslogd_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/syslogd"),
  },
  #[cfg(feature = "tac")]
  applet {
    name: "tac",
    main: "tac",
    entrypoint: Entrypoint::CStyle(crate::coreutils::tac::tac_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/tac"),
  },
  #[cfg(feature = "tail")]
  applet {
    name: "tail",
    main: "tail",
    entrypoint: Entrypoint::CStyle(crate::coreutils::tail::tail_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/tail"),
  },
  #[cfg(feature = "tar")]
  applet {
    name: "tar",
    main: "tar",
    entrypoint: Entrypoint::CStyle(crate::archival::tar::tar_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/tar"),
  },
  #[cfg(feature = "taskset")]
  applet {
    name: "taskset",
    main: "taskset",
    entrypoint: Entrypoint::CStyle(crate::util_linux::taskset::taskset_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/taskset"),
  },
  #[cfg(feature = "tc")]
  applet {
    name: "tc",
    main: "tc",
    entrypoint: Entrypoint::CStyle(crate::networking::tc::tc_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/tc"),
  },
  #[cfg(feature = "tcpsvd")]
  applet {
    name: "tcpsvd",
    main: "tcpudpsvd",
    entrypoint: Entrypoint::CStyle(crate::networking::tcpudp::tcpudpsvd_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/tcpsvd"),
  },
  #[cfg(feature = "tee")]
  applet {
    name: "tee",
    main: "tee",
    entrypoint: Entrypoint::CStyle(crate::coreutils::tee::tee_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/tee"),
  },
  #[cfg(feature = "telnet")]
  applet {
    name: "telnet",
    main: "telnet",
    entrypoint: Entrypoint::CStyle(crate::networking::telnet::telnet_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/telnet"),
  },
  #[cfg(feature = "telnetd")]
  applet {
    name: "telnetd",
    main: "telnetd",
    entrypoint: Entrypoint::CStyle(crate::networking::telnetd::telnetd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/telnetd"),
  },
  #[cfg(feature = "test")]
  applet {
    name: "test",
    main: "test",
    entrypoint: Entrypoint::CStyle(crate::coreutils::test::test_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/test"),
  },
  #[cfg(feature = "tftp")]
  applet {
    name: "tftp",
    main: "tftp",
    entrypoint: Entrypoint::CStyle(crate::networking::tftp::tftp_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/tftp"),
  },
  #[cfg(feature = "tftpd")]
  applet {
    name: "tftpd",
    main: "tftpd",
    entrypoint: Entrypoint::CStyle(crate::networking::tftp::tftpd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/tftpd"),
  },
  #[cfg(feature = "time")]
  applet {
    name: "time",
    main: "time",
    entrypoint: Entrypoint::CStyle(crate::miscutils::time::time_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/time"),
  },
  #[cfg(feature = "timeout")]
  applet {
    name: "timeout",
    main: "timeout",
    entrypoint: Entrypoint::CStyle(crate::coreutils::timeout::timeout_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/timeout"),
  },
  #[cfg(feature = "top")]
  applet {
    name: "top",
    main: "top",
    entrypoint: Entrypoint::CStyle(crate::procps::top::top_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/top"),
  },
  #[cfg(feature = "touch")]
  applet {
    name: "touch",
    main: "touch",
    entrypoint: Entrypoint::CStyle(crate::coreutils::touch::touch_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/touch"),
  },
  #[cfg(feature = "tr")]
  applet {
    name: "tr",
    main: "tr",
    entrypoint: Entrypoint::CStyle(crate::coreutils::tr::tr_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/tr"),
  },
  #[cfg(feature = "traceroute")]
  applet {
    name: "traceroute",
    main: "traceroute",
    entrypoint: Entrypoint::CStyle(crate::networking::traceroute::traceroute_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/traceroute"),
  },
  #[cfg(feature = "traceroute6")]
  applet {
    name: "traceroute6",
    main: "traceroute6",
    entrypoint: Entrypoint::CStyle(crate::networking::traceroute::traceroute6_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/traceroute6"),
  },
  #[cfg(feature = "tree")]
  applet {
    name: "tree",
    main: "tree",
    entrypoint: Entrypoint::SafeStyle(crate::modern::st::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/tree"),
  },
  #[cfg(feature = "true")]
  applet {
    name: "true",
    main: "true",
    entrypoint: Entrypoint::SafeStyle(crate::coreutils::r#true::true_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/true"),
  },
  #[cfg(feature = "truncate")]
  applet {
    name: "truncate",
    main: "truncate",
    entrypoint: Entrypoint::CStyle(crate::coreutils::truncate::truncate_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/truncate"),
  },
  #[cfg(feature = "ts")]
  applet {
    name: "ts",
    main: "ts",
    entrypoint: Entrypoint::CStyle(crate::miscutils::ts::ts_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/ts"),
  },
  #[cfg(all(feature = "tty", not(feature = "modern-tty")))]
  applet {
    name: "tty",
    main: "tty",
    entrypoint: Entrypoint::CStyle(crate::coreutils::tty::tty_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/tty"),
  },
  #[cfg(feature = "ttysize")]
  applet {
    name: "ttysize",
    main: "ttysize",
    entrypoint: Entrypoint::CStyle(crate::miscutils::ttysize::ttysize_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/ttysize"),
  },
  #[cfg(feature = "tunctl")]
  applet {
    name: "tunctl",
    main: "tunctl",
    entrypoint: Entrypoint::CStyle(crate::networking::tunctl::tunctl_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/tunctl"),
  },
  #[cfg(feature = "ubiattach")]
  applet {
    name: "ubiattach",
    main: "ubi_tools",
    entrypoint: Entrypoint::CStyle(crate::miscutils::ubi_tools::ubi_tools_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ubiattach"),
  },
  #[cfg(feature = "ubidetach")]
  applet {
    name: "ubidetach",
    main: "ubi_tools",
    entrypoint: Entrypoint::CStyle(crate::miscutils::ubi_tools::ubi_tools_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ubidetach"),
  },
  #[cfg(feature = "ubimkvol")]
  applet {
    name: "ubimkvol",
    main: "ubi_tools",
    entrypoint: Entrypoint::CStyle(crate::miscutils::ubi_tools::ubi_tools_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ubimkvol"),
  },
  #[cfg(feature = "ubirename")]
  applet {
    name: "ubirename",
    main: "ubirename",
    entrypoint: Entrypoint::CStyle(crate::miscutils::ubirename::ubirename_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ubirename"),
  },
  #[cfg(feature = "ubirmvol")]
  applet {
    name: "ubirmvol",
    main: "ubi_tools",
    entrypoint: Entrypoint::CStyle(crate::miscutils::ubi_tools::ubi_tools_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ubirmvol"),
  },
  #[cfg(feature = "ubirsvol")]
  applet {
    name: "ubirsvol",
    main: "ubi_tools",
    entrypoint: Entrypoint::CStyle(crate::miscutils::ubi_tools::ubi_tools_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ubirsvol"),
  },
  #[cfg(feature = "ubiupdatevol")]
  applet {
    name: "ubiupdatevol",
    main: "ubi_tools",
    entrypoint: Entrypoint::CStyle(crate::miscutils::ubi_tools::ubi_tools_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/ubiupdatevol"),
  },
  #[cfg(feature = "udhcpc")]
  applet {
    name: "udhcpc",
    main: "udhcpc",
    entrypoint: Entrypoint::CStyle(crate::networking::udhcp::dhcpc::udhcpc_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/udhcpc"),
  },
  #[cfg(feature = "udhcpc6")]
  applet {
    name: "udhcpc6",
    main: "udhcpc6",
    entrypoint: Entrypoint::CStyle(crate::networking::udhcp::d6_dhcpc::udhcpc6_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/udhcpc6"),
  },
  #[cfg(feature = "udhcpd")]
  applet {
    name: "udhcpd",
    main: "udhcpd",
    entrypoint: Entrypoint::CStyle(crate::networking::udhcp::dhcpd::udhcpd_main),
    install_loc: InstallLoc::DIR_USR_SBIN,
    usage: std::include_str!("../usage/udhcpd"),
  },
  #[cfg(feature = "udpsvd")]
  applet {
    name: "udpsvd",
    main: "tcpudpsvd",
    entrypoint: Entrypoint::CStyle(crate::networking::tcpudp::tcpudpsvd_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/udpsvd"),
  },
  #[cfg(feature = "uevent")]
  applet {
    name: "uevent",
    main: "uevent",
    entrypoint: Entrypoint::CStyle(crate::util_linux::uevent::uevent_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/uevent"),
  },
  #[cfg(feature = "umount")]
  applet {
    name: "umount",
    main: "umount",
    entrypoint: Entrypoint::SafeStyle(crate::modern::umount::run_and_exit),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/umount"),
  },
  #[cfg(feature = "uname")]
  applet {
    name: "uname",
    main: "uname",
    entrypoint: Entrypoint::CStyle(crate::coreutils::uname::uname_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/uname"),
  },
  #[cfg(feature = "unexpand")]
  applet {
    name: "unexpand",
    main: "expand",
    entrypoint: Entrypoint::CStyle(crate::coreutils::expand::expand_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/unexpand"),
  },
  #[cfg(feature = "uniq")]
  applet {
    name: "uniq",
    main: "uniq",
    entrypoint: Entrypoint::CStyle(crate::coreutils::uniq::uniq_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/uniq"),
  },
  #[cfg(feature = "unix2dos")]
  applet {
    name: "unix2dos",
    main: "dos2unix",
    entrypoint: Entrypoint::CStyle(crate::coreutils::dos2unix::dos2unix_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/unix2dos"),
  },
  #[cfg(feature = "unlink")]
  applet {
    name: "unlink",
    main: "unlink",
    entrypoint: Entrypoint::CStyle(crate::coreutils::unlink::unlink_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/unlink"),
  },
  #[cfg(feature = "unlzma")]
  applet {
    name: "unlzma",
    main: "unlzma",
    entrypoint: Entrypoint::CStyle(crate::archival::bbunzip::unlzma_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/unlzma"),
  },
  #[cfg(feature = "unshare")]
  applet {
    name: "unshare",
    main: "unshare",
    entrypoint: Entrypoint::CStyle(crate::util_linux::unshare::unshare_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/unshare"),
  },
  #[cfg(feature = "unxz")]
  applet {
    name: "unxz",
    main: "unxz",
    entrypoint: Entrypoint::CStyle(crate::archival::bbunzip::unxz_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/unxz"),
  },
  #[cfg(feature = "unzip")]
  applet {
    name: "unzip",
    main: "unzip",
    entrypoint: Entrypoint::CStyle(crate::archival::unzip::unzip_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/unzip"),
  },
  #[cfg(feature = "uptime")]
  applet {
    name: "uptime",
    main: "uptime",
    entrypoint: Entrypoint::CStyle(crate::procps::uptime::uptime_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/uptime"),
  },
  #[cfg(feature = "users")]
  applet {
    name: "users",
    main: "who",
    entrypoint: Entrypoint::CStyle(crate::coreutils::who::who_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/users"),
  },
  #[cfg(feature = "usleep")]
  applet {
    name: "usleep",
    main: "usleep",
    entrypoint: Entrypoint::CStyle(crate::coreutils::usleep::usleep_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/usleep"),
  },
  #[cfg(feature = "uudecode")]
  applet {
    name: "uudecode",
    main: "uudecode",
    entrypoint: Entrypoint::CStyle(crate::coreutils::uudecode::uudecode_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/uudecode"),
  },
  #[cfg(feature = "uuencode")]
  applet {
    name: "uuencode",
    main: "uuencode",
    entrypoint: Entrypoint::CStyle(crate::coreutils::uuencode::uuencode_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/uuencode"),
  },
  #[cfg(feature = "vconfig")]
  applet {
    name: "vconfig",
    main: "vconfig",
    entrypoint: Entrypoint::CStyle(crate::networking::vconfig::vconfig_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/vconfig"),
  },
  #[cfg(feature = "vi")]
  applet {
    name: "vi",
    main: "vi",
    entrypoint: Entrypoint::CStyle(crate::editors::vi::vi_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/vi"),
  },
  #[cfg(feature = "vlock")]
  applet {
    name: "vlock",
    main: "vlock",
    entrypoint: Entrypoint::CStyle(crate::loginutils::vlock::vlock_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/vlock"),
  },
  #[cfg(feature = "volname")]
  applet {
    name: "volname",
    main: "volname",
    entrypoint: Entrypoint::CStyle(crate::miscutils::volname::volname_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/volname"),
  },
  #[cfg(feature = "w")]
  applet {
    name: "w",
    main: "who",
    entrypoint: Entrypoint::CStyle(crate::coreutils::who::who_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/w"),
  },
  #[cfg(feature = "wall")]
  applet {
    name: "wall",
    main: "wall",
    entrypoint: Entrypoint::CStyle(crate::util_linux::wall::wall_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/wall"),
  },
  #[cfg(feature = "watch")]
  applet {
    name: "watch",
    main: "watch",
    entrypoint: Entrypoint::SafeStyle(crate::modern::watch::run_and_exit),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/watch"),
  },
  #[cfg(feature = "watchdog")]
  applet {
    name: "watchdog",
    main: "watchdog",
    entrypoint: Entrypoint::CStyle(crate::miscutils::watchdog::watchdog_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/watchdog"),
  },
  #[cfg(feature = "wc")]
  applet {
    name: "wc",
    main: "wc",
    entrypoint: Entrypoint::CStyle(crate::coreutils::wc::wc_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/wc"),
  },
  #[cfg(feature = "wget")]
  applet {
    name: "wget",
    main: "wget",
    entrypoint: Entrypoint::CStyle(crate::networking::wget::wget_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/wget"),
  },
  #[cfg(feature = "which")]
  applet {
    name: "which",
    main: "which",
    entrypoint: Entrypoint::CStyle(crate::debianutils::which::which_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/which"),
  },
  #[cfg(feature = "who")]
  applet {
    name: "who",
    main: "who",
    entrypoint: Entrypoint::CStyle(crate::coreutils::who::who_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/who"),
  },
  #[cfg(feature = "whoami")]
  applet {
    name: "whoami",
    main: "whoami",
    entrypoint: Entrypoint::CStyle(crate::coreutils::whoami::whoami_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/whoami"),
  },
  #[cfg(feature = "whois")]
  applet {
    name: "whois",
    main: "whois",
    entrypoint: Entrypoint::CStyle(crate::networking::whois::whois_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/whois"),
  },
  #[cfg(feature = "xargs")]
  applet {
    name: "xargs",
    main: "xargs",
    entrypoint: Entrypoint::SafeStyle(crate::modern::xargs::run_and_exit),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/xargs"),
  },
  #[cfg(feature = "xxd")]
  applet {
    name: "xxd",
    main: "xxd",
    entrypoint: Entrypoint::CStyle(crate::util_linux::hexdump_xxd::xxd_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/xxd"),
  },
  #[cfg(feature = "xz")]
  applet {
    name: "xz",
    main: "unxz",
    entrypoint: Entrypoint::CStyle(crate::archival::bbunzip::unxz_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/xz"),
  },
  #[cfg(feature = "xzcat")]
  applet {
    name: "xzcat",
    main: "unxz",
    entrypoint: Entrypoint::CStyle(crate::archival::bbunzip::unxz_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/xzcat"),
  },
  #[cfg(feature = "yes")]
  applet {
    name: "yes",
    main: "yes",
    entrypoint: Entrypoint::SafeStyle(crate::coreutils::yes::yes_main),
    install_loc: InstallLoc::DIR_USR_BIN,
    usage: std::include_str!("../usage/yes"),
  },
  #[cfg(feature = "zcat")]
  applet {
    name: "zcat",
    main: "gunzip",
    entrypoint: Entrypoint::CStyle(crate::archival::bbunzip::gunzip_main),
    install_loc: InstallLoc::DIR_BIN,
    usage: std::include_str!("../usage/zcat"),
  },
  #[cfg(feature = "zcip")]
  applet {
    name: "zcip",
    main: "zcip",
    entrypoint: Entrypoint::CStyle(crate::networking::zcip::zcip_main),
    install_loc: InstallLoc::DIR_SBIN,
    usage: std::include_str!("../usage/zcip"),
  },

];

// Compile-time verification that `applets` is strictly sorted for binary search.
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
  while i < applets.len() {
    assert!(
      str_lt(applets[i - 1].name, applets[i].name),
      "applets table must be strictly sorted by name for binary search"
    );
    i += 1;
  }
};
