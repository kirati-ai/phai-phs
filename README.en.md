<p align="center"><img src="docs/brand/logo/phs-logo-3d-wide.png" width="560" alt="ภาษาไผ่ · PHS"></p>

<h1 align="center">ภาษาไผ่ · PHS</h1>

<p align="center"><a href="README.md">ภาษาไทย</a> · <b>English</b></p>

<p align="center"><b>Rust-fast. Bamboo-light.</b><br>
2-8 ms median response per page · 18 MB of RAM for the site and its database together · one file on the server<br>
<i>เร็วแบบ Rust · แข็งแรงและเบาแบบไผ่</i></p>

<p align="center">A server-side language: one file is one page, save and refresh to see it, yet every page is compiled into a program before it goes live.</p>

---

## 1. What PHS is, and what the name means

**PHS stands for Phai Hypertext Server.** Each word names what it does.

| Word | Meaning |
|---|---|
| **Phai (ไผ่)** | The Phai family of software. ไผ่ (phai) is bamboo, a Thai plant that is light, strong and quick to grow, the qualities this language aims for. And **Phai is Thai with one letter changed**: software made by Thai people, Thai first, open to the whole world |
| **Hypertext** | Documents that link to one another, that is HTML, the basic medium of the web. This language exists to make hypertext |
| **Server** | It runs on the server side: pages are made on the server and finished HTML is sent to the browser |

The same name runs through every layer: pages are `.phs` files, code in a page opens with the tag `<?phs ... ?>`,
a site packed for the server is a `.phsa` file (PHS archive), and the tool is the command `phs`.
Its Thai name is **ภาษาไผ่** (phasa phai, "the Phai language"), the web language of the Phai family.

Technically, PHS is an **ahead-of-time compiled server-side template language that is translated into Rust**.
Developers write pages as HTML with values and conditions in them; the PHS translator turns each page into Rust source
(source-to-source translation), and the Rust compiler builds a single native program that is both the web server and the site.

## 2. Background and rationale: why bring Rust to the web

### 2.1 Common problems of server-side web development

1. **Runtime interpretation overhead.** Most popular web languages translate or interpret the program while serving each request,
   so they spend more CPU and memory than the work itself needs, and servers must grow as users grow.
2. **Errors found in production.** A misspelt variable, a mismatched type or an unchecked empty value is
   usually found when the first user opens that page, not when the developer writes it.
3. **Security depends on the developer's memory.** The web's most common vulnerabilities, such as cross-site scripting (XSS),
   cross-site request forgery (CSRF) and SQL injection, come from forgetting a single step, such as escaping a value before showing it.
4. **Complex deployment.** The server needs an interpreter, extensions and layers of configuration to look after and update for the life of the system.

### 2.2 The properties of Rust that answer them

- **Compiled to machine code:** no interpretation while running, and no garbage collector pausing the program from time to time.
- **Memory safety by design:** Rust's ownership system prevents buffer overflows,
  use-after-free and data races at compile time, the cause of many severe vulnerabilities in server software.
- **Strong static typing:** a value that may be absent must be declared as `Option` and every case handled,
  so the compiler checks the whole program before it is used.

### 2.3 The approach of PHS

Rust is fast and safe, but writing a website in Rust directly is still hard for most people. PHS therefore **joins the
"one file is one page" model web developers know with the Rust compiler**, and lets the language do the steps developers tend to forget:

| What PHS does for you | Result |
|---|---|
| Analyses where each value sits in the page at compile time and escapes it for that context (context-aware escaping): text, attribute, URL, `<script>` | XSS does not come from forgetting, and a value placed somewhere dangerous fails the build |
| Adds and checks a CSRF token in every form sent by POST | A form sent from another site is refused before it reaches the developer's code |
| Keeps `.phs` pages for display only; reading and writing data lives in the `.rs` file beside each page, with values passed to SQL as parameters | Display is separated from logic (separation of concerns), and SQL injection becomes much less likely |
| Builds every page, the web server and the Phai database (Phai SQL) into one program | No interpreter on the server; a site goes live as one file that can be signed |

## 3. Performance results

**Preliminary figures** (one round, an older measuring tool, a busy machine; all to be measured again with keep-alive: section 3.3)
The same page to the byte, the same machine, the same measuring tool: PHS answers **1.5 to 2.2 times** as many requests as Apache + PHP 8.4 + OPcache,
even though PHS reads the database on every request while PHP reads its data from an array OPcache keeps in memory, which is lighter work.

**Pages served per second** (more is better)

| Page measured | People at once | PHS | Apache + PHP 8.4 | PHS is faster by |
|---|---:|---:|---:|---:|
| Shop page `/products` (100 products, 19 KB) | 32 | **2,060** | 994 | **2.1×** |
| Shop page `/products` | 8 | **1,430** | 909 | **1.6×** |
| Home page `/` | 32 | **1,883** | 1,203 | **1.6×** |
| Home page `/` | 8 | **2,019** | 1,246 | **1.6×** |

How to read it: the first row means that with 32 people opening the shop page at the same time, all the time, PHS serves 2,060 pages a second
and Apache + PHP serves 994, so PHS takes about twice as many people on the same machine.

**What each person feels, and the resources used** (shop page, 32 people at once)

| | PHS | Apache + PHP 8.4 |
|---|---|---|
| Usual wait for a page (half of all requests are faster, p50) | **8.1 ms** | 14.8-15.8 ms |
| Wait at the slowest moments (99% of requests are faster, p99) | **58-70 ms** | 145-187 ms |
| Failed answers | 0 | 0 |
| Memory after the run | **18 MB** for the site and its built-in database | 25 + 74 MB (other sites were running too, so not directly comparable) |
| What goes on the server | **one 4.9 MB file** (pages, shop and phai-sql together) | Apache, PHP, extensions, `.php` files |

Each figure is the mean of 2 runs; every run is in [docs/bench.md](docs/bench.md).

### 3.1 Why it is fast

- **Nothing is translated while serving:** `.phs` becomes Rust and is compiled at build time, so each request runs machine code.
- **Escaping is decided at compile time:** the compiler knows whether each value is in text, an attribute, a URL or `<script>`, and picks the escaping in advance.
- **The database is inside the program:** phai-sql needs no trip to another process and no socket in between.
- **Pages start going out before they are finished:** every 16 KB is sent at once, so a large page does not wait for its end.
- **One program, nothing else to install:** no interpreter, no modules to load at start.

### 3.2 How it was measured (repeatable)

- **Machine:** DesktopServer, Windows 11, 2026-12-12 · both sides ran on the same machine as the measuring tool
- **PHS:** the example [ร้านไผ่ (Raan Phai)](examples/raan-phai), built with `phs build --release`, run with every default, reading phai-sql on every request
- **PHP:** Apache 2.4 + mod_php 8.4 + OPcache as already configured, nothing tuned; the same page written in PHP
- **Tool:** `phs bench URL --conns N --seconds 8`, each side in turn, 2 rounds, a new connection for every request on both sides
- **Identical output:** `/products` is 19,049 bytes on both sides

### 3.3 Limits of the measurement

Written here so that readers can judge for themselves.

- **The machine was not idle:** other builds were running during the runs (about 36% CPU in total), so figures vary between rounds.
- **That version of the tool waited for the server to close the connection before stopping the clock**, whereas a browser stops once the answer is complete, so the side that closes more slowly may have been at some disadvantage.
  The tool has been fixed (2026-12-12): it stops at the length or the last chunk the answer's head gives, as browsers do; every figure will be measured again with it.
- **This table closes the connection after every request:** PHS has keep-alive now; figures for PHS alone are in docs/bench.md and docs/load-history.csv (for example 200 kept connections: 51,835 requests a second on a debug build, 2026-12-15), and both sides will be measured again with keep-alive on an idle machine.
- **Not yet measured on Linux,** where PHS will really run.

## 4. Benefits

### 4.1 For developers

- **Errors are found while writing:** the compiler points at the file and line in the `.phs` that is wrong, before any user sees it.
- **No security steps to remember:** escaping, CSRF, safe cookies and per-user limits are the language's defaults.
- **Quick to learn:** pages are HTML using only Rust's `if`, `for` and function calls; complex logic lives in `.rs` files that are tested apart from the pages.
- **A short development loop:** `phs dev` rebuilds and refreshes the browser on every save.
- **Simple deployment:** `phs pack` makes a single `.phsa` file; the server switches to the new version without dropping users.

### 4.2 For users and organisations

- **Few resources:** a site with its database uses about 18 MB of memory, so old or inexpensive machines serve more users, cutting hardware and energy costs.
- **Fast answers:** no interpretation while running, and no pauses to collect garbage.
- **A small attack surface:** no interpreter on the server, no shell to call, and on Linux each site lives inside its own wall (Landlock, seccomp).
- **Data stays with its owner:** it works without outside services or an internet connection, and installs on any common Linux.

## 5. A look at the language

```html
<?phs layout "main" ?>
<h1>สินค้าทั้งหมด <?= thai_digits(products.len()) ?> รายการ</h1>
<ul>
<?phs for p in products { ?>
  <li><a href="<?= p.url() ?>"><?= p.name ?></a> · <?= baht(p.price) ?></li>
<?phs } ?>
</ul>
```

A page (`products.phs`) is paired with its code (`products.rs`), just as a `.phf` form is paired with its `.rs` in สตูดิโอไผ่ · Phai Studio.
The page shows values; the code fetches data and answers events.

```rust
pub fn load(req: &Request, db: &Db) -> Result<Page> {
    Ok(Page { products: db.products(100)? })
}
```

## 6. Security

PHS treats security as a property of **the language and its runtime**, not a duty the developer must remember every time.
This section sets out the threat model, the design principles, the defences at each layer, the evidence from testing, and the limits that remain.
The plan in detail is in [docs/blueprint.md](docs/blueprint.md) section 6.1; how to report a vulnerability is in 6.6.

### 6.1 Threat model

| Element | Assumption |
|---|---|
| **Attacker** | On the internet, needs no account, can send requests of any form and in any number, and **has automated tools and AI as good as the developers'** |
| **Assets** | The site's data (database, uploaded files, sessions), the server machine, other sites on the same machine, and users' browsers |
| **Trust boundaries** | (1) network → HTTP/FastCGI readers, (2) user input → the site's pages and code, (3) the site's program → the operating system, (4) `.phsa` files → the server (supply chain) |
| **Out of scope** | Anyone who already has root on the server, and physical attacks |

### 6.2 Design principles

1. **Secure by default:** every defence is on without configuration; turning one off must be written deliberately, can be searched for, and is reported by `phs audit` every time.
2. **Defense in depth:** if one layer fails, the next still limits the damage: language → protocol → browser → operating system.
3. **Least privilege:** each site runs as its own user, never root, and reaches only its own files.
4. **Fail closed:** an ambiguous request is refused, not interpreted into passing.
5. **Memory safety throughout:** every PHS crate a visitor's data reaches and every site `phs new` creates declares `#![forbid(unsafe_code)]`.
6. **Minimal outside dependencies:** no crates from outside; everything builds offline, reducing supply-chain risk.
7. **No dynamic code execution:** no `eval`, no deserialising data back into objects (unserialize), and no loading libraries at run time.

### 6.3 Defences by layer

Mapped to OWASP Top 10 (2021) categories and CWE identifiers, for comparison with international standards.

| Layer | Threat | PHS mechanism | Reference |
|---|---|---|---|
| **Language (compile time)** | Cross-site scripting | The compiler analyses where every `<?= ?>` sits and escapes for that context: text, attribute, URL (refusing `javascript:` `data:` `vbscript:`; a value in the middle of an address is percent-encoded, so it cannot add parameters), `<script>` (as JSON). A value placed in `on...=`, `style` or a tag name **fails the build**. Raw HTML only comes from a deliberate `Html::trusted` | A03, CWE-79 |
| | SQL injection | `.phs` pages cannot reach the database, values are passed as parameters, `phs audit` warns about every SQL built with `format!` | A03, CWE-89 |
| | Memory errors | Rust prevents buffer overflows, use-after-free and data races at compile time; `unsafe` is forbidden in every crate a visitor's data reaches, except one file of phai-crypto that calls the processor's AES instructions (a test fails if it spreads) | CWE-119, CWE-416, CWE-362 |
| **HTTP protocol** | HTTP request smuggling | A strict RFC 9112 reader: refuses Content-Length together with Transfer-Encoding, two Content-Lengths, unknown codings (501), folded headers and CR in headers | CWE-444 |
| | Header injection | Header names and values from a page's code are stripped of control characters, and a page cannot set `Content-Length` or `Transfer-Encoding` itself | CWE-113 |
| | Path traversal | URLs are decoded once; `..`, `\` and control characters are refused; files in `public/` and files sent with `Reply::file` are opened with `openat2(RESOLVE_BENEATH)` on Linux so the kernel guarantees they stay inside the folder; files whose names begin with a dot are never served; a file outside the site needs `Reply::file_anywhere`, on purpose, and `phs audit` flags every use | A01, CWE-22 |
| | Open redirect | `Reply::redirect` accepts only addresses within the same site, refusing `//`, `\` and control characters; going to another site needs a deliberate `redirect_away` | A01, CWE-601 |
| **Browser policy** | Cross-site request forgery | `Sec-Fetch-Site` and `Origin` are checked **before the body is read**, together with a double-submit token the compiler puts in every POST form; uploaded files are not written to disk before the token is valid | A01, CWE-352 |
| | Clickjacking and injected scripts | `Content-Security-Policy` with a per-request nonce (the compiler adds it to every `<script>`), `frame-ancestors`, `X-Frame-Options`, `X-Content-Type-Options: nosniff`, `Referrer-Policy`, `Permissions-Policy`, and HSTS over HTTPS | A05, CWE-1021 |
| | Cookie theft | Cookies are `HttpOnly`, `SameSite=Lax`, `Secure` and named `__Host-` over HTTPS; `X-Forwarded-Proto` is trusted only from configured proxies | A05, CWE-1004 |
| **Authentication** | Session fixation | `req.renew_session()` issues a new session after sign-in | A07, CWE-384 |
| | Password storage | SHA-512-crypt, a random 16-byte salt, 100,000 rounds | A02, CWE-916 |
| | Password guessing | Delays by user name together with address, and by address: after 3 failures, wait 1, 2, 4 ... seconds, up to 15 minutes; a user name from all addresses together waits at most 2 seconds. **No account lockout**, so it cannot be used to lock other people out; a successful sign-in clears only that name, never the address's count | A07, CWE-307 |
| **Availability** | Resource exhaustion | Request heads must arrive within 10 seconds, bodies at least 16 KB/s (against slowloris), one address may hold 32 connections at once (beyond that, 503) and 100 requests a second (beyond that, 429), counting tables capped at 100,000 entries, body size limits and 64 MiB per part, a page may run at most 30 seconds, and a page that panics answers 500 for that request only | CWE-400, CWE-770 |
| **Operating system** | Privilege escalation and spreading after a breach | Each site walls itself in before its first request: **Landlock** (read only its own files and the system's libraries, write only its own data folder), **seccomp** (cannot start other programs) and `NO_NEW_PRIVS`; the data folder is 0700 and its files 0600, and the server will not start if the data folder is under `public/` | A01, CWE-250 |
| **Supply chain** | Swapping or altering a site's program | `.phsa` files are signed with Ed25519 over the SHA-512 of the whole file; the server copies the file first, then checks and unpacks that copy (against time-of-check/time-of-use); hashes of the source and of the build are recorded for tracing | A08, CWE-494, CWE-367 |
| **Detection** | Attacks nobody sees | Every refusal is one line in the log (status, reason, address, path, **never the query, form, cookie or token**), at most 20 lines a second; `phs serve status` sums up heavy senders and scanned paths; `phs firewall` writes rules for the system firewall | A09, CWE-778 |

### 6.4 Evidence from testing

- **Fuzzing:** `apps/phs-fuzz` feeds random input to the 8 readers that take data from outside (HTTP, FastCGI, multipart, path, escaping, the compiler, the configuration file, `.phsa`)
  and checks the properties that must hold (for example, no resulting path contains `..`, and a served file is always inside `public/`). **Each ran for 2 hours, all 8, on the latest code (2026-12-17), and found no faults.**
- **The runtime's certificate** ([docs/cert/phs.md](docs/cert/phs.md)): each point of RFC 9112, FastCGI 1.0, RFC 7578, 3986, 6265, Fetch Metadata, CSP and 17 ceilings
  is tied to a test that runs; all four parts pass on Windows and Linux x86_64.
- **Known attacks** are fired at a real server in automated tests: request smuggling, folded headers, 15 forms of path escape from `public/`, a 100 KB path, slowloris and floods from one address.
- **The operating-system wall** was tested on Alpine Linux (kernel 6.18, Landlock ABI 7): running `/bin/sh`, reading `/etc/shadow`, writing `/etc/passwd`,
  overwriting its own program, reading another site's files and writing `/tmp` were **all refused**, while the site's normal work all succeeded.
- **Signing:** `phs serve` tests confirm that unsigned versions, and versions altered by even one byte, do not go live once the machine has keys.
- **Faults found by testing and fixed:** header names a page could malform, an open redirect through `/\t/evil`, a signature version line that was not checked,
  and 503 answers lost as connection resets when the queue was full. Each has a permanent test so it cannot return.
- **A security review of the code (2026-12-12)** found, and we fixed: escaping of values in `<script>` (templates, regular expressions, comments), values in `srcset` and `<base>`,
  random numbers that must come from the kernel only, `Reply::file` kept inside the site, password delays that could lock others out, signing when a key is broken,
  work that grew as the square when sessions were full, and `phs audit` reading one line at a time. Each has a permanent test.

### 6.5 Known limits

We publish these so that users can weigh the risk themselves.

- **The operating-system wall is on Linux only;** AppContainer and Job Objects are planned for Windows.
- **A memory budget per request exists** (`--max-memory`, 256 MB by default; past it, that request alone gets a 500), but **no memory or process limits for a whole site yet (rlimit),** and no limits yet on where a site may connect out to.
- **No built-in HTTPS yet:** by default PHS listens on 127.0.0.1:8080, with nginx or Apache holding TLS in front.
- **A machine with no `/etc/phs/keys/` folder at all still accepts unsigned `.phsa` files** (logging a warning each time; once the folder exists, even a key that cannot be read refuses them), and the `phs` program itself is not yet signed.
- **No third-party audit yet.**

### 6.6 Reporting a vulnerability

Please report privately through **Report a vulnerability** on this repository's Security tab, not in a public issue.
Every confirmed vulnerability gets a test that attacks it before it is fixed, then a signed release.

## 7. Getting started

**Install (0.3.2)**: download from https://phai-phs.monrak.net/download (made into `out/package/` by `sh tools/installers.sh`, docs/release.md step 8). Every package carries `src/`, the source `phs new` builds new sites on:

- **Linux** (x86_64 or ARM64: Alpine, Phai OS, Debian, Ubuntu, Fedora): `tar xzf phs-0.3.2-linux-x86_64.tar.gz && cd phs-0.3.2-linux-x86_64 && sudo sh install.sh`
  puts `phs` in `/usr/local/bin` and the source in `/usr/local/share/phs/src`, makes the user `phs`, `/etc/phs`, `/var/lib/phs`, `/var/log/phs` and the systemd or OpenRC service; without sudo, `~/.local/bin/phs` to write sites with.
  Running it again with a newer package upgrades in place and never writes over settings; `sh install.sh --uninstall` takes away only what it put (`--purge` sites and data too).
- **Windows** x86_64: unzip `phs-0.3.2-windows-x86_64.zip` and put the folder on PATH (keep `src` beside `phs.exe`) (a setup.exe waits on Phai Studio: phai-studio docs/requests.md).

Every page a PHS site serves carries a small signature at its end, "This page was made by PHS in X ms · how it is measured": PHS's default, not a term of the licence (NOTICE). A site switches it off in its `Cargo.toml`: `signature = false` under `[package.metadata.phs]`.

```
phs new myshop          create a new site
phs dev                 run it, see changes on save
phs build --release     build into one program
phs pack --sign         pack into a signed .phsa
phs serve               run many sites on a server, switch versions without dropping users
phs bench URL           measure speed yourself
phs export              every page as plain .html files, no server needed
```

**PHS's website and manual (คู่มือภาษาไผ่)**, itself a PHS site, the manual under `/manual` (in Thai for now): run it with `cd website && phs dev` and open http://127.0.0.1:8080,
or make the html files with `cd website && sh build.sh` and open `website/html/index.html`, no server needed · source in [website/](website) (the manual in [website/pages/manual](website/pages/manual))

Quick start: [docs/start.md](docs/start.md) · the language specification: [docs/phs.md](docs/phs.md) · example: [examples/raan-phai](examples/raan-phai) (these documents are in Thai)

## 8. Status (2026-12-19, 0.3.2, a test release)

**Working:**
- `.phs` translated to Rust with escaping by place; the commands `phs new` `dev` `build` `check` `audit` `pack` `serve` `bench` `export`
- Its own HTTP server with keep-alive (a connection kept 5 s, at most 1,000 requests; `--keep-alive` to change), and FastCGI behind nginx or Apache
- Sessions, CSRF, uploads streamed to disk part by part (`--max-upload`), a memory budget per request (`--max-memory`)
- The runtime's certificate complete (section 6.4), fuzzing 2 hours per reader included
- Packages for Linux x86_64, ARM64 and Windows x86_64 (section 7); phai-phs.monrak.net runs on PHS 0.3.2; the packages to download carry phs-db, phs-form and phai-sql in `src/vendor/` (since 0.3.2)
- One set of phai-os crates inside (phai-http, phai-tls, phai-crypto...); the source package (`tools/package.sh`) builds without phai-os beside it
- PHP sites converted to run on PHS (`phs-convert`; the whole of Phai ERP matched PHP in 99.7% of its tests, 2026-12-14)
- Phai's own outgoing HTTPS (TLS 1.3 and 1.2) for `curl_*` and mail

**Not yet:**
- `.deb`, `.apk`, `.rpm` packages and a Windows setup.exe
- Built-in HTTPS for incoming requests (section 6.5), the operating-system wall on Windows, rlimit per site, a signed `phs`
- `install.sh` tested step by step on a real Linux machine, and `phs serve` on a real ARM machine

The whole plan: [docs/blueprint.md](docs/blueprint.md) · where the work stands: [HANDOFF.md](HANDOFF.md)

---

<p align="center">ภาษาไผ่ · PHS, made with Rust · GPL-2.0-or-later (LICENSE) with the PHS Runtime Exception (LICENSES/PHS-runtime-exception.txt): open source, to use, change and share under the GPL-2.0; the sites and programs you make with PHS are yours, to sell or keep closed; a changed version given out takes another name (NOTICE) · part of <b>Phai</b>: software that runs on our own machines and depends on no one</p>
