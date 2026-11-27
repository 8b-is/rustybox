# Changelog

All notable changes to `rustybox` and `rustybox-core` are documented in this file.

## [0.4.0] - 2026-11-27

### Performance
- **Zero-alloc O(log N) static dispatch tables**:
  - Replaced `lazy_static! { Vec<applet> }` (399 runtime `.push()` allocations + O(N) linear scan on every startup) in `applets/applet_tables.rs` and `libbb/appletlib.rs` with a compile-time `pub const applets: &[applet]` slice, compile-time strict sort verification, and `binary_search_by_key`.
  - Replaced linear `match` chains in `modern.rs` and `crates/rustybox-core/main.rs` with compile-time sorted static dispatch tables and zero-copy `args_os()` forwarding directly into uutils `uumain`.
- **8.24x faster `sha256sum` & crypto crate deduplication**:
  - Aligned `md-5` (`0.11`), `sha1` (`0.11`), `sha2` (`0.11`), and `sha3` (`0.12`) with `uu_cksum` (`digest 0.11`), eliminating duplicate RustCrypto crates from the binary and enabling runtime ARMv8 SHA2 / x86 SHA-NI hardware acceleration (`160.0 MB/s -> 1,317.3 MB/s` on Apple Silicon).
  - Replaced per-byte `format!("{b:02x}")` heap allocations in `modern/hashsum.rs` with a stack hex lookup table and a reusable 128 KiB read buffer.
- **6.64x faster `grep -n` & 6.44x faster `grep -F`**:
  - Bypassed `std::io::StdoutLock`'s internal `LineWriter` (which split flushes on every `\n` into per-line `write(1)` syscalls) with a 64 KiB `BufWriter<RawStdout>` across `modern/grep.rs`, `modern/compress.rs`, `modern/find.rs`, `modern/tar.rs`, and `modern/hashsum.rs`.
  - Enabled `MmapChoice::auto()` in `grep-searcher`, native `RegexMatcherBuilder::fixed_strings(true)` for `-F`/`fgrep`, streaming directory traversal for `-r`, and stack integer formatting for line numbers (`245.8 MB/s -> 1,631.2 MB/s` on 32 MiB `grep -n`).
- **2.37x faster `gunzip -c`, 1.39x faster `gzip -c`, 1.58x faster `tar -cf`, 1.45x faster `tar -tf`**:
  - Added 64 KiB `BufReader`/`BufWriter` buffering and a 64 KiB copy loop in `modern/compress.rs` and `modern/tar.rs` (eliminating unbuffered 512-byte tar block syscalls and binary-stream `LineWriter` flushes).
- **Faster `find` & `xargs`**:
  - Cached per-entry `lstat` metadata and captured `SystemTime::now()` once per traversal in `modern/find.rs`, writing raw Unix path bytes via 64 KiB buffered stdout (`1.17x faster`).
  - Zero-copy token slicing in `modern/xargs.rs` avoiding per-token `String` allocations and per-chunk `Vec` cloning (`1.12x faster`).
- **Release profile tuning (`Cargo.toml`)**:
  - Enabled `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, and `strip = "symbols"` with targeted `opt-level = 3` on hot SIMD/hash/compression crates while keeping cold CLI crates at `opt-level = 'z'`, cutting the `rustybox-core` release binary by **6.4%** (`9.53 MB -> 8.93 MB`).

### Fixes
- Fixed standalone feature definitions in `Cargo.toml` for `modern-printenv`, `modern-whoami`, `modern-link`, `modern-unlink`, and `modern-logname` so each pulls in its required `dep:uu_*` crate when enabled independently.
- Supported release-suffixed multicall binary names (e.g. `rustybox-core-x86_64-unknown-linux-musl`) in `crates/rustybox-core/main.rs` and `libbb/appletlib.rs`.
- Generated `rustybox-core` applet listings dynamically from the compile-time dispatch table (and added `--list`), removing stale Linux-only names on non-Linux hosts.
- Added unit and end-to-end test suite in `crates/rustybox-core/main.rs`.

## [0.3.0] - 2026-07

- Resurrected c2rust BusyBox tree on modern Rust nightly (edition 2021) with dual-architecture static musl builds (`x86_64` + `aarch64`), `wild` linker + UPX release pipeline, and `rustybox-core` MIT edition with 85+ memory-safe applets.
