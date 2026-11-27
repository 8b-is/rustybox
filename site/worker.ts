/**
 * rustybox.io — Cloudflare Worker (v0.4.0)
 *
 * Implements:
 *  - Cloudflare Search for Agents at `/.well-known/search`
 *    supporting RFC 10008 `HTTP QUERY`, `GET ?q=`, and `POST` (JSON/text)
 *    returning ranked Markdown passages with relevance scores & canonical URL anchors.
 *  - Markdown content negotiation (`Accept: text/markdown` -> `/llms.txt`).
 *  - Strict security headers (CSP, HSTS, nosniff, DENY framing, Permissions-Policy).
 *  - Immutable caching for static binary/media assets & SWR caching for HTML/JSON.
 *  - Workers Version Retention metadata header (`X-Worker-Version`) & structured JSON logs.
 */

export interface AssetFetcher {
  fetch(input: Request | string | URL, init?: RequestInit): Promise<Response>;
}

export interface WorkerVersionMetadata {
  readonly id: string;
  readonly tag: string;
  readonly timestamp: string;
}

export interface WorkerExecutionContext {
  waitUntil(promise: Promise<unknown>): void;
  passThroughOnException(): void;
}

export interface Env {
  readonly ASSETS: AssetFetcher;
  readonly CF_VERSION_METADATA?: WorkerVersionMetadata;
  readonly SITE_VERSION?: string;
  readonly AGENT_SEARCH_ENABLED?: string;
}

export interface SearchPassage {
  readonly id: string;
  readonly title: string;
  readonly url: string;
  readonly anchor: string;
  readonly category: string;
  readonly tags: readonly string[];
  readonly markdown: string;
}

export interface RankedPassage extends SearchPassage {
  readonly score: number;
}

const SITE_ORIGIN = "https://rustybox.io";
const SEARCH_ENDPOINT = "/.well-known/search";
const MAX_QUERY_BYTES = 4096;
const DEFAULT_LIMIT = 5;
const MAX_LIMIT = 15;

// Paths internal to Worker deployment that must never be served publicly.
const BLOCKED_INTERNAL_PATHS = new Set<string>([
  "/worker.ts",
  "/worker.js",
  "/wrangler.jsonc",
  "/wrangler.toml",
  "/.assetsignore",
]);

const IMMUTABLE_ASSET_RE =
  /\.(?:png|jpe?g|gif|webp|avif|ico|svg|woff2?|ttf|otf|css|js|mjs)$/i;

/**
 * Curated v0.4.0 knowledge corpus for `/.well-known/search`.
 * Every passage links to a real canonical anchor on rustybox.io.
 */
export const CORPUS: readonly SearchPassage[] = [
  {
    id: "overview",
    title: "rustybox v0.4.0 — BusyBox, Reborn in Rust",
    url: `${SITE_ORIGIN}/#why`,
    anchor: "#why",
    category: "overview",
    tags: [
      "rustybox",
      "v0.4.0",
      "busybox",
      "rust",
      "static",
      "musl",
      "zero-c",
      "kernel8",
      "vakedkernel",
      "entheai",
      "userland",
    ],
    markdown: [
      "Rustybox v0.4.0 is a free-range, non-GMO fork of BusyBox compiled into a single fully-static Linux binary for `x86_64` and `aarch64` (`musl`).",
      "It has zero runtime dependencies (`not a dynamic executable`) and serves as the official userland for **kernel8** (`8b-is/kernel8`), **vakedkernel 🜂**, and **Entheai** (`entropy-om/entheai`) agent sandboxes.",
      "Available in two editions: `rustybox-core` (**MIT**, 93 memory-safe applets on Linux / 91 on macOS, zero GPL code) and `rustybox` (**GPL-2.0-only**, 399 full BusyBox parity applets).",
    ].join("\n\n"),
  },
  {
    id: "benchmarks",
    title: "v0.4.0 Verified Performance & Optimization Benchmarks",
    url: `${SITE_ORIGIN}/#benchmarks`,
    anchor: "#benchmarks",
    category: "benchmarks",
    tags: [
      "benchmarks",
      "performance",
      "v0.4.0",
      "dispatch",
      "throughput",
      "binary-size",
      "lto",
      "io",
      "buffer",
      "speed",
      "sha256sum",
      "grep",
      "gunzip",
      "tar",
    ],
    markdown: [
      "Verified head-to-head `rustybox-core` release benchmarks (`aarch64-apple-darwin`, `rustc 1.99.0-nightly`) after v0.4.0's `O(log N)` compile-time static dispatch, 64 KiB `BufWriter<RawStdout>`, RustCrypto HW acceleration, and fat LTO refactor:",
      "- **Release binary size:** 9.53 MB -> **8.93 MB** (**-6.4%**)",
      "- **`sha256sum` (64 MiB):** 400.12 ms (160.0 MB/s) -> **48.59 ms (1,317.3 MB/s)** (**8.24x faster**)",
      "- **`grep -n` (32 MiB, ~82k matches):** 130.23 ms (245.8 MB/s) -> **19.62 ms (1,631.2 MB/s)** (**6.64x faster**)",
      "- **`grep -F` (32 MiB fixed-string):** 114.95 ms (278.4 MB/s) -> **17.86 ms (1,792.3 MB/s)** (**6.44x faster**)",
      "- **`gunzip -c` (16 MiB -> stdout):** 38.20 ms (419.6 MB/s) -> **16.10 ms (995.5 MB/s)** (**2.37x faster**)",
      "- **`tar -cf` / `tar -tf` (2,000 files):** **1.58x** (61.01 ms) / **1.45x** (12.07 ms) faster; **`grep -r`**: **1.43x** faster; **`gzip -c`**: **1.39x** faster; **`find`**: **1.17x** faster; **`xargs`**: **1.12x** faster; **`cat`**: 3,743.9 MB/s; **`wc -l`**: 2,570.7 MB/s; symlink dispatch: 9.94 ms (**1.03x** faster, zero-alloc `O(log N)`).",
    ].join("\n"),
  },
  {
    id: "harness-timeout",
    title: "Agentic Harness & Deterministic Timeout Execution",
    url: `${SITE_ORIGIN}/#harness`,
    anchor: "#harness",
    category: "agents",
    tags: [
      "timeout",
      "agent",
      "agentic",
      "harness",
      "sandbox",
      "flock",
      "xargs",
      "watch",
      "sigterm",
      "sigkill",
      "exit-124",
      "microvm",
    ],
    markdown: [
      "Autonomous coding agents require deterministic process bounding inside minimal containers and microVMs.",
      "Rustybox ships `timeout` (`uu_timeout`), `flock`, `xargs`, `watch`, `setsid`, `nohup`, `nice`, `chrt`, and `ionice` inside the single static binary:",
      "```sh",
      "rustybox-core timeout --signal=TERM --kill-after=5s 30s ./agent-tool",
      "# Escalates SIGTERM -> SIGKILL cleanly and returns standard exit code 124.",
      "```",
    ].join("\n"),
  },
  {
    id: "install-musl",
    title: "Install Static musl Binaries (x86_64 & aarch64)",
    url: `${SITE_ORIGIN}/#install`,
    anchor: "#install",
    category: "install",
    tags: [
      "install",
      "download",
      "curl",
      "x86_64",
      "aarch64",
      "arm64",
      "musl",
      "static",
      "slim",
      "upx",
      "releases",
      "sha256sum",
    ],
    markdown: [
      "Grab fully-static musl binaries directly from GitHub Releases (`https://github.com/8b-is/rustybox/releases`):",
      "```sh",
      "# x86_64 static musl (MIT core)",
      "curl -LO https://github.com/8b-is/rustybox/releases/latest/download/rustybox-core-x86_64-unknown-linux-musl",
      "chmod +x rustybox-core-x86_64-unknown-linux-musl && ./rustybox-core-x86_64-unknown-linux-musl --version",
      "",
      "# aarch64 static musl (MIT core)",
      "curl -LO https://github.com/8b-is/rustybox/releases/latest/download/rustybox-core-aarch64-unknown-linux-musl",
      "```",
      "Ultra-compact `*-slim` builds (stripped + `upx --best --lzma`, ~3.2 MB) and full GPL-2.0 builds are published alongside `.sha256` checksums.",
    ].join("\n"),
  },
  {
    id: "install-docker",
    title: "Docker FROM scratch & Source Builds",
    url: `${SITE_ORIGIN}/#install`,
    anchor: "#install",
    category: "install",
    tags: [
      "docker",
      "container",
      "scratch",
      "dockerfile",
      "cargo",
      "build",
      "source",
      "wild",
    ],
    markdown: [
      "Drop the static binary directly into a zero-libc `FROM scratch` image (~3.2 MB with `-slim`):",
      "```dockerfile",
      "FROM scratch",
      "COPY rustybox-core-slim-x86_64-unknown-linux-musl /bin/rustybox",
      'ENTRYPOINT ["/bin/rustybox"]',
      "```",
      "Or compile the MIT edition from source with `cargo build --release -p rustybox-core` (or `docker/build.sh --all-features` on macOS/Windows).",
    ].join("\n"),
  },
  {
    id: "toolbox-core",
    title: "Interactive Applet Toolbox — 93 MIT Core Applets",
    url: `${SITE_ORIGIN}/#tools`,
    anchor: "#tools",
    category: "applets",
    tags: [
      "applets",
      "toolbox",
      "uutils",
      "ripgrep",
      "grep",
      "egrep",
      "fgrep",
      "find",
      "walkdir",
      "cat",
      "ls",
      "cp",
      "mv",
      "rm",
      "wc",
      "head",
      "tail",
      "sort",
      "uniq",
      "cut",
      "tr",
      "dd",
      "base64",
      "shuf",
      "nproc",
    ],
    markdown: [
      "`rustybox-core` links 93 memory-safe applets on Linux (91 on macOS) directly into one multicall binary with zero subprocessing:",
      "- **Search & Traversal:** `grep`, `egrep`, `fgrep` (ripgrep `grep-regex` + `grep-searcher`), `find` (`walkdir` + `globset`)",
      "- **Files & Text:** `cat`, `ls`, `cp`, `mv`, `rm`, `mkdir`, `rmdir`, `ln`, `link`, `unlink`, `pwd`, `touch`, `chmod`, `chown`, `stat`, `df`, `du`, `head`, `tail`, `wc`, `sort`, `uniq`, `cut`, `tr`, `tac`, `nl`, `tee`, `fold`, `expand`, `unexpand`, `comm`, `split`, `paste`, `dd`, `truncate`, `base64`, `shuf`, `seq`, `printf`, `realpath`, `readlink`, `mktemp`, `sync`, `mountpoint`",
      "- **System & Ops:** `timeout`, `xargs`, `watch`, `flock`, `setsid`, `nohup`, `nice`, `chrt`, `ionice`, `env`, `printenv`, `date`, `uname`, `arch`, `nproc`, `id`, `whoami`, `logname`, `tty`, `hostid`, `sleep`, `true`, `false`, `factor`",
    ].join("\n"),
  },
  {
    id: "toolbox-crypto-archives",
    title: "Hashes (RustCrypto) & Archives (tar, gzip, bzip2, xz)",
    url: `${SITE_ORIGIN}/#tools`,
    anchor: "#tools",
    category: "applets",
    tags: [
      "sha256sum",
      "sha512sum",
      "sha3sum",
      "sha1sum",
      "md5sum",
      "cksum",
      "sum",
      "rustcrypto",
      "hash",
      "tar",
      "gzip",
      "gunzip",
      "zcat",
      "bzip2",
      "bunzip2",
      "bzcat",
      "xz",
      "unxz",
      "xzcat",
      "flate2",
      "archive",
    ],
    markdown: [
      "Pure-Rust cryptographic hashing and archive compression built into `rustybox-core` (MIT) with zero OpenSSL or zlib C dependencies:",
      "- **Hashes (RustCrypto):** `sha256sum`, `sha512sum`, `sha3sum`, `sha1sum`, `md5sum`, plus `cksum` and `sum`.",
      "- **Archives (`tar-rs`, `flate2`, `bzip2`, `xz2`):** `tar`, `gzip`, `gunzip`, `zcat`, `bzip2`, `bunzip2`, `bzcat`, `xz`, `unxz`, `xzcat`.",
    ].join("\n"),
  },
  {
    id: "editions-licensing",
    title: "Dual-Edition Licensing — MIT Core vs Full GPL-2.0",
    url: `${SITE_ORIGIN}/#security`,
    anchor: "#security",
    category: "licensing",
    tags: [
      "license",
      "licensing",
      "mit",
      "gpl",
      "gpl-2.0",
      "rustybox-core",
      "full",
      "ash",
      "hush",
      "awk",
      "sed",
      "vi",
      "wget",
      "ip",
      "ifconfig",
      "mount",
      "init",
    ],
    markdown: [
      "Rustybox ships in two clean editions so teams never face licensing ambiguity:",
      "- **`rustybox-core` (MIT):** Compiles **zero GPL code**. Contains 93 memory-safe applets on Linux (91 on macOS) built exclusively on permissive crates (`uutils`, `ripgrep`, `RustCrypto`, `tar`, `flate2`).",
      "- **`rustybox` (GPL-2.0-only):** Full BusyBox-lineage multicall binary with 399 applets including `ash`, `hush`, `awk`, `sed`, `vi`, `wget`, `ip`, `ifconfig`, `mount`, `umount`, and `init`.",
    ].join("\n"),
  },
  {
    id: "security-cve",
    title: "Security Posture, 0 Active CVEs & Sigstore Provenance",
    url: `${SITE_ORIGIN}/docs/cve-report.html`,
    anchor: "#security",
    category: "security",
    tags: [
      "security",
      "cve",
      "vulnerabilities",
      "audit",
      "cosign",
      "sigstore",
      "provenance",
      "memory-safety",
      "supply-chain",
      "wild",
      "upx",
    ],
    markdown: [
      "Upstream BusyBox accumulated **64 historical CVEs** (buffer overflows, use-after-free, parser exploits). Rustybox currently tracks **0 active CVEs** (live status at `/cve-status.json` and `/docs/cve-report.html`).",
      "Official GitHub Releases run a supply-chain secured pipeline: keyless **Sigstore `cosign`** source archive signing, static linking with the **`wild`** linker, and `upx --best --lzma` compression (including stripped `*-slim` builds).",
    ].join("\n\n"),
  },
  {
    id: "search-for-agents",
    title: "Cloudflare Search for Agents & RFC 10008 HTTP QUERY",
    url: `${SITE_ORIGIN}/#agents`,
    anchor: "#agents",
    category: "agents",
    tags: [
      "rfc-10008",
      "query",
      "http-query",
      "well-known",
      "search",
      "llms.txt",
      "markdown",
      "cloudflare",
      "agents",
      "discovery",
    ],
    markdown: [
      "`rustybox.io` implements Cloudflare **Search for Agents** discovery (`<meta name=\"agent:endpoint\" content=\"/.well-known/search\">` and `<link rel=\"alternate\" type=\"text/markdown\" href=\"/llms.txt\">`).",
      "Query `/.well-known/search` using RFC 10008 `HTTP QUERY` (plain text or JSON body), `GET /.well-known/search?q=<terms>`, or `POST /.well-known/search` to receive ranked `text/markdown` passages with relevance scores and canonical URL anchors.",
    ].join("\n\n"),
  },
  {
    id: "docs-and-links",
    title: "Documentation, Resurrection Story & Sponsorship",
    url: `${SITE_ORIGIN}/docs/`,
    anchor: "#sponsor",
    category: "docs",
    tags: [
      "docs",
      "documentation",
      "migration",
      "story",
      "c2rust",
      "sponsor",
      "github",
      "contributing",
    ],
    markdown: [
      "- **Full Docs & Applet Registry:** `https://rustybox.io/docs/`",
      "- **Source Repository:** `https://github.com/8b-is/rustybox`",
      "- **Resurrection Story:** `https://pocoo.vaked.dev/posts/2026-07-20-resurrecting-rustybox.html`",
      "- **GitHub Sponsors:** `https://github.com/sponsors/8b-is`",
    ].join("\n"),
  },
];

// --- Tokenization & BM25-style ranking (pure, stateless per request) ---

function tokenize(input: string): string[] {
  return input
    .toLowerCase()
    .replace(/[^a-z0-9._/-]+/g, " ")
    .split(/\s+/)
    .map((t) => t.replace(/^[-./]+|[-./]+$/g, ""))
    .filter((t) => t.length >= 2);
}

const CORPUS_DOCS = CORPUS.map((passage) => {
  const titleTokens = tokenize(passage.title);
  const tagTokens = passage.tags.flatMap((t) => tokenize(t));
  const bodyTokens = tokenize(passage.markdown);
  const allTokens = [...titleTokens, ...tagTokens, ...bodyTokens];
  const tf = new Map<string, number>();
  for (const tok of allTokens) {
    tf.set(tok, (tf.get(tok) ?? 0) + 1);
  }
  return {
    passage,
    titleSet: new Set(titleTokens),
    tagSet: new Set(tagTokens),
    tf,
    docLen: Math.max(1, allTokens.length),
    fullLower: `${passage.title}\n${passage.tags.join(" ")}\n${passage.markdown}`.toLowerCase(),
  };
});

const AVG_DOC_LEN =
  CORPUS_DOCS.reduce((acc, d) => acc + d.docLen, 0) / Math.max(1, CORPUS_DOCS.length);

const DOC_FREQ = (() => {
  const df = new Map<string, number>();
  for (const doc of CORPUS_DOCS) {
    for (const term of doc.tf.keys()) {
      df.set(term, (df.get(term) ?? 0) + 1);
    }
  }
  return df;
})();

export function searchCorpus(
  rawQuery: string,
  limit: number = DEFAULT_LIMIT,
  category?: string,
): RankedPassage[] {
  const safeLimit = Math.max(1, Math.min(MAX_LIMIT, Math.floor(limit) || DEFAULT_LIMIT));
  const catFilter = category?.trim().toLowerCase() || "";
  const query = rawQuery.trim();
  const qLower = query.toLowerCase();
  const terms = tokenize(query);

  const candidates = CORPUS_DOCS.filter(
    (doc) => !catFilter || doc.passage.category.toLowerCase() === catFilter,
  );

  if (terms.length === 0) {
    return candidates.slice(0, safeLimit).map((doc, idx) => ({
      ...doc.passage,
      score: Number((1 - idx * 0.05).toFixed(2)),
    }));
  }

  const N = CORPUS_DOCS.length;
  const k1 = 1.4;
  const b = 0.75;
  const scored: Array<{ passage: SearchPassage; raw: number }> = [];

  for (const doc of candidates) {
    let raw = 0;

    // Exact phrase boost
    if (qLower.length >= 3 && doc.fullLower.includes(qLower)) {
      raw += 4.5;
    }

    for (const term of terms) {
      const df = DOC_FREQ.get(term) ?? 0;
      const idf = Math.log(1 + (N - df + 0.5) / (df + 0.5));
      const freq = doc.tf.get(term) ?? 0;

      if (freq > 0) {
        const denom = freq + k1 * (1 - b + b * (doc.docLen / AVG_DOC_LEN));
        raw += idf * ((freq * (k1 + 1)) / denom);
      } else {
        // Prefix / substring partial match for technical tokens like "sha256" or "musl"
        for (const key of doc.tf.keys()) {
          if (key.includes(term) || term.includes(key)) {
            raw += 0.45 * idf;
            break;
          }
        }
      }

      if (doc.titleSet.has(term)) raw += 2.2;
      if (doc.tagSet.has(term)) raw += 1.8;
    }

    if (raw > 0) {
      scored.push({ passage: doc.passage, raw });
    }
  }

  scored.sort((a, b) => b.raw - a.raw);
  const topRaw = scored[0]?.raw ?? 1;

  return scored.slice(0, safeLimit).map((item) => {
    const normalized = Math.min(0.99, Math.max(0.05, (item.raw / topRaw) * 0.98));
    return {
      ...item.passage,
      score: Number(normalized.toFixed(2)),
    };
  });
}

// --- Bounded body reader (prevents unbounded memory buffering) ---

async function readBoundedText(
  request: Request,
  maxBytes: number,
): Promise<{ ok: true; text: string } | { ok: false; status: number; error: string }> {
  const clHeader = request.headers.get("Content-Length");
  if (clHeader !== null) {
    const declared = Number(clHeader);
    if (Number.isFinite(declared) && declared > maxBytes) {
      return { ok: false, status: 413, error: `Query body exceeds ${maxBytes} bytes.` };
    }
  }

  if (!request.body) {
    return { ok: true, text: "" };
  }

  const reader = request.body.getReader();
  const chunks: Uint8Array[] = [];
  let total = 0;

  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      if (!value) continue;
      total += value.byteLength;
      if (total > maxBytes) {
        await reader.cancel();
        return { ok: false, status: 413, error: `Query body exceeds ${maxBytes} bytes.` };
      }
      chunks.push(value);
    }
  } finally {
    reader.releaseLock();
  }

  const merged = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    merged.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return { ok: true, text: new TextDecoder().decode(merged) };
}

interface ParsedQueryInput {
  query: string;
  limit: number;
  category?: string;
  wantsJson: boolean;
}

async function parseSearchRequest(
  request: Request,
  url: URL,
): Promise<{ ok: true; data: ParsedQueryInput } | { ok: false; status: number; error: string }> {
  const accept = request.headers.get("Accept") ?? "";
  const formatParam = url.searchParams.get("format")?.toLowerCase();
  const wantsJson =
    formatParam === "json" ||
    (accept.includes("application/json") && !accept.includes("text/markdown"));

  let query = url.searchParams.get("q") ?? url.searchParams.get("query") ?? "";
  let limit = Number(url.searchParams.get("limit") ?? DEFAULT_LIMIT);
  let category = url.searchParams.get("category") ?? undefined;

  if (request.method === "QUERY" || request.method === "POST") {
    const bodyRes = await readBoundedText(request, MAX_QUERY_BYTES);
    if (!bodyRes.ok) return bodyRes;

    const rawBody = bodyRes.text.trim();
    const contentType = (request.headers.get("Content-Type") ?? "").toLowerCase();

    if (rawBody.length > 0) {
      if (contentType.includes("application/json") || rawBody.startsWith("{")) {
        try {
          const parsed = JSON.parse(rawBody) as Record<string, unknown>;
          if (typeof parsed.q === "string") query = parsed.q;
          else if (typeof parsed.query === "string") query = parsed.query;
          if (typeof parsed.limit === "number") limit = parsed.limit;
          if (typeof parsed.category === "string") category = parsed.category;
        } catch {
          return { ok: false, status: 400, error: "Invalid JSON query payload." };
        }
      } else if (contentType.includes("application/x-www-form-urlencoded")) {
        const params = new URLSearchParams(rawBody);
        query = params.get("q") ?? params.get("query") ?? query;
        if (params.has("limit")) limit = Number(params.get("limit"));
        if (params.has("category")) category = params.get("category") ?? undefined;
      } else {
        query = rawBody;
      }
    }
  }

  return {
    ok: true,
    data: {
      query: query.trim(),
      limit: Number.isFinite(limit) ? limit : DEFAULT_LIMIT,
      category,
      wantsJson,
    },
  };
}

function sanitizeMarkdownInline(text: string): string {
  return text.replace(/[\r\n`]+/g, " ").replace(/\s+/g, " ").trim();
}

function formatMarkdownResults(
  query: string,
  method: string,
  results: readonly RankedPassage[],
  version: string,
): string {
  const safeQuery = sanitizeMarkdownInline(query);
  const headerLines = [
    `# rustybox.io — Agent Search Results`,
    ``,
    `> Query: \`${safeQuery || "(directory)"}\` · Engine: \`rustybox-search/${version}\` · Method: \`${method}\` · Matches: \`${results.length}\``,
    `> Canonical LLMs index: ${SITE_ORIGIN}/llms.txt`,
    ``,
  ];

  if (results.length === 0) {
    headerLines.push(
      `No direct passages matched \`${safeQuery}\`.`,
      ``,
      `Try querying: \`timeout\`, \`static musl\`, \`aarch64\`, \`docker\`, \`benchmarks\`, \`sha256sum\`, \`mit\`, or \`cve\`.`,
    );
    return headerLines.join("\n");
  }

  const sections = results.map((r, i) =>
    [
      `---`,
      ``,
      `## ${i + 1}. ${r.title}`,
      `- **URL:** ${r.url}`,
      `- **Anchor:** \`${r.anchor}\` · **Category:** \`${r.category}\` · **Score:** \`${r.score.toFixed(2)}\``,
      ``,
      r.markdown,
      ``,
    ].join("\n"),
  );

  return [...headerLines, ...sections].join("\n");
}

// --- Security & Caching Headers ---

function buildCsp(pathname: string): string {
  const isPost = pathname.startsWith("/posts/");
  const scriptSrc = isPost
    ? "script-src 'self' 'unsafe-inline' https://cdn.jsdelivr.net"
    : "script-src 'self' 'unsafe-inline'";
  const fontSrc = isPost ? "font-src 'self' https://cdn.jsdelivr.net" : "font-src 'self'";
  return [
    "default-src 'self'",
    scriptSrc,
    "style-src 'self' 'unsafe-inline'",
    "img-src 'self' data:",
    fontSrc,
    "connect-src 'self'",
    "object-src 'none'",
    "base-uri 'self'",
    "form-action 'self'",
    "frame-ancestors 'none'",
    "upgrade-insecure-requests",
  ].join("; ");
}

function applySecurityHeaders(
  headers: Headers,
  pathname: string,
  env: Env,
  isAgentEndpoint: boolean,
): void {
  headers.set("Content-Security-Policy", buildCsp(pathname));
  headers.set("X-Content-Type-Options", "nosniff");
  headers.set("X-Frame-Options", "DENY");
  headers.set("Referrer-Policy", "strict-origin-when-cross-origin");
  headers.set(
    "Permissions-Policy",
    "camera=(), microphone=(), geolocation=(), payment=(), usb=(), interest-cohort=()",
  );
  headers.set("Strict-Transport-Security", "max-age=31536000; includeSubDomains; preload");
  headers.set("Cross-Origin-Opener-Policy", "same-origin");
  headers.set("Cross-Origin-Resource-Policy", isAgentEndpoint ? "cross-origin" : "same-origin");

  // Discovery headers on HTML pages and root
  const ct = headers.get("Content-Type") ?? "";
  if (ct.includes("text/html")) {
    headers.set(
      "Link",
      `</.well-known/search>; rel="search", </llms.txt>; rel="alternate"; type="text/markdown"`,
    );
    headers.set("Accept-Query", "text/plain, application/json");
  }

  if (env.CF_VERSION_METADATA?.id) {
    headers.set("X-Worker-Version", env.CF_VERSION_METADATA.id);
  }
}

function applyCacheHeaders(headers: Headers, pathname: string): void {
  if (IMMUTABLE_ASSET_RE.test(pathname)) {
    headers.set("Cache-Control", "public, max-age=31536000, immutable");
    return;
  }
  if (pathname === "/cve-status.json") {
    headers.set("Cache-Control", "public, max-age=300, stale-while-revalidate=600");
    return;
  }
  if (pathname === "/llms.txt") {
    headers.set("Content-Type", "text/markdown; charset=utf-8");
    headers.set("Cache-Control", "public, max-age=300, stale-while-revalidate=3600");
    return;
  }
  if (pathname === "/.well-known/security.txt") {
    headers.set("Cache-Control", "public, max-age=86400");
    return;
  }
  headers.set("Cache-Control", "public, max-age=300, stale-while-revalidate=86400");
}

async function handleAgentSearch(request: Request, url: URL, env: Env): Promise<Response> {
  const version = env.SITE_VERSION ?? "0.4.0";
  const headers = new Headers({
    "Allow": "QUERY, GET, POST, HEAD, OPTIONS",
    "Accept-Query": "text/plain, application/json",
    "Access-Control-Allow-Origin": "*",
    "Access-Control-Allow-Methods": "QUERY, GET, POST, HEAD, OPTIONS",
    "Access-Control-Allow-Headers": "Content-Type, Accept",
    "Vary": "Accept, Accept-Encoding",
    "X-Robots-Tag": "noindex",
    "X-Agent-Search-Engine": `rustybox-search/${version}`,
  });

  if (request.method === "OPTIONS") {
    applySecurityHeaders(headers, SEARCH_ENDPOINT, env, true);
    return new Response(null, { status: 204, headers });
  }

  if (!["QUERY", "GET", "POST", "HEAD"].includes(request.method)) {
    applySecurityHeaders(headers, SEARCH_ENDPOINT, env, true);
    return new Response("Method Not Allowed. Use QUERY, GET, or POST.", {
      status: 405,
      headers,
    });
  }

  const parsed = await parseSearchRequest(request, url);
  if (!parsed.ok) {
    headers.set("Content-Type", "text/plain; charset=utf-8");
    headers.set("Cache-Control", "no-store");
    applySecurityHeaders(headers, SEARCH_ENDPOINT, env, true);
    return new Response(parsed.error, { status: parsed.status, headers });
  }

  const { query, limit, category, wantsJson } = parsed.data;
  const results = searchCorpus(query, limit, category);

  headers.set("X-Result-Count", String(results.length));
  // RFC 10008 QUERY & GET are safe and idempotent -> edge-cacheable; POST is uncached.
  headers.set(
    "Cache-Control",
    request.method === "POST" ? "no-store" : "public, max-age=60, s-maxage=300",
  );
  applySecurityHeaders(headers, SEARCH_ENDPOINT, env, true);

  console.log(
    JSON.stringify({
      event: "agent_search",
      method: request.method,
      query_len: query.length,
      result_count: results.length,
      format: wantsJson ? "json" : "markdown",
      version_id: env.CF_VERSION_METADATA?.id ?? "local",
    }),
  );

  if (wantsJson) {
    headers.set("Content-Type", "application/json; charset=utf-8");
    const body = JSON.stringify(
      {
        version,
        method: request.method,
        query,
        total: results.length,
        results: results.map((r) => ({
          id: r.id,
          title: r.title,
          url: r.url,
          anchor: r.anchor,
          category: r.category,
          score: r.score,
          markdown: r.markdown,
        })),
      },
      null,
      2,
    );
    return new Response(request.method === "HEAD" ? null : body, { status: 200, headers });
  }

  headers.set("Content-Type", "text/markdown; charset=utf-8");
  const markdown = formatMarkdownResults(query, request.method, results, version);
  return new Response(request.method === "HEAD" ? null : markdown, { status: 200, headers });
}

export default {
  async fetch(
    request: Request,
    env: Env,
    _ctx: WorkerExecutionContext,
  ): Promise<Response> {
    const url = new URL(request.url);
    const pathname = url.pathname;

    // 1. Block internal Worker config/source files from public asset resolution
    if (BLOCKED_INTERNAL_PATHS.has(pathname)) {
      const headers = new Headers({ "Content-Type": "text/plain; charset=utf-8" });
      applySecurityHeaders(headers, pathname, env, false);
      return new Response("Not Found", { status: 404, headers });
    }

    // 2. Cloudflare Search for Agents endpoint (RFC 10008 HTTP QUERY + GET + POST)
    if (pathname === SEARCH_ENDPOINT || pathname === `${SEARCH_ENDPOINT}/`) {
      return handleAgentSearch(request, url, env);
    }

    // 3. Markdown content negotiation on root (`Accept: text/markdown`)
    const accept = request.headers.get("Accept") ?? "";
    if (
      (pathname === "/" || pathname === "/index.html") &&
      (request.method === "GET" || request.method === "HEAD") &&
      accept.includes("text/markdown") &&
      !accept.includes("text/html")
    ) {
      const llmsUrl = new URL("/llms.txt", url.origin);
      const assetResp = await env.ASSETS.fetch(new Request(llmsUrl.toString(), request));
      const headers = new Headers(assetResp.headers);
      headers.set("Content-Type", "text/markdown; charset=utf-8");
      headers.set("Vary", "Accept");
      headers.set("Link", `</.well-known/search>; rel="search"`);
      applyCacheHeaders(headers, "/llms.txt");
      applySecurityHeaders(headers, "/llms.txt", env, true);
      return new Response(request.method === "HEAD" ? null : assetResp.body, {
        status: assetResp.status,
        headers,
      });
    }

    // 4. Static Assets passthrough with strict security headers & immutable caching
    const assetResp = await env.ASSETS.fetch(request);
    const headers = new Headers(assetResp.headers);
    const isAgentDoc = pathname === "/llms.txt";
    applyCacheHeaders(headers, pathname);
    applySecurityHeaders(headers, pathname, env, isAgentDoc);

    return new Response(request.method === "HEAD" ? null : assetResp.body, {
      status: assetResp.status,
      statusText: assetResp.statusText,
      headers,
    });
  },
};
