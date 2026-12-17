//! The targets: each reader, its seeds, and what it promises.

use phai_fuzz::Target;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub fn all() -> Vec<Target> {
    vec![
        Target { name: "http", text: false, seeds: http_seeds, run: http },
        Target { name: "fastcgi", text: false, seeds: fastcgi_seeds, run: fastcgi },
        Target { name: "multipart", text: false, seeds: multipart_seeds, run: multipart },
        Target { name: "path", text: true, seeds: path_seeds, run: path },
        Target { name: "escape", text: true, seeds: escape_seeds, run: escape },
        Target { name: "compile", text: true, seeds: compile_seeds, run: compile },
        Target { name: "toml", text: true, seeds: toml_seeds, run: toml },
        Target { name: "phsa", text: false, seeds: phsa_seeds, run: phsa },
    ]
}

/// This process's own folder: a public/ with files in it and a secret beside it. main() makes it
/// before the first input, so clearing old blocks' folders is never timed as that input's hang.
pub fn place() -> &'static Path {
    static P: OnceLock<PathBuf> = OnceLock::new();
    P.get_or_init(|| {
        // each block is a process of its own that ends with exit(): the folders of blocks
        // that ended over 10 minutes ago are cleared by the next one, so runs leave no heap
        let tmp = std::env::temp_dir();
        for e in std::fs::read_dir(&tmp).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age > std::time::Duration::from_secs(600));
            if old && name.strip_prefix("phs-fuzz-").is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
        let d = tmp.join(format!("phs-fuzz-{}", std::process::id()));
        let _ = std::fs::create_dir_all(d.join("public/css"));
        let _ = std::fs::write(d.join("public/css/site.css"), "p{}");
        let _ = std::fs::write(d.join("public/ไผ่.txt"), "x");
        let _ = std::fs::write(d.join("public/.env"), "SECRET");
        let _ = std::fs::write(d.join("secret.txt"), "no");
        let _ = std::fs::create_dir_all(d.join("uploads"));
        d
    })
}

fn b(v: &[&str]) -> Vec<Vec<u8>> {
    v.iter().map(|s| s.as_bytes().to_vec()).collect()
}

// ---- HTTP: the head, the body, and what PHS reads of them -------------------------------------

static ROUTES: &[phs::Route] = &[
    phs::Route { segs: &[], file: "pages/index.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("product"), phs::Seg::Param("id")], file: "pages/product/[id].phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("product"), phs::Seg::Lit("new")], file: "pages/product/new.phs", open: false },
    phs::Route { segs: &[phs::Seg::Lit("สินค้า")], file: "pages/สินค้า.phs", open: false },
];

fn http_seeds() -> Vec<Vec<u8>> {
    b(&[
        "GET / HTTP/1.1\r\nHost: a\r\n\r\n",
        "GET /product/7?x=1 HTTP/1.1\r\nHost: a\r\nCookie: phs_csrf=abc; phs_session=x\r\n\r\n",
        "POST /login HTTP/1.1\r\nHost: a\r\nOrigin: http://a\r\nSec-Fetch-Site: same-origin\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: 20\r\nCookie: __Host-phs_csrf=t\r\nX-Forwarded-Proto: https\r\n\r\nname=%E0%B8%AA&_csrf=t",
        "POST / HTTP/1.1\r\nHost: a\r\nTransfer-Encoding: chunked\r\nContent-Length: 4\r\n\r\n5\r\nhello\r\n0\r\n\r\n",
        "GET /%2e%2e/%c0%ae/..%5c/%E0%B8%AA%E0%B8%B4 HTTP/1.1\r\nHost: a\r\n\r\n",
        "GET / HTTP/1.0\r\nHost: a\r\nCookie: a=1\r\nCookie: phs_csrf=\"x\"; =; ;;\r\n\r\n",
    ])
}

fn http(data: &[u8]) {
    let lim = phai_http::Limits::default();
    let mut r = std::io::BufReader::new(data);
    let Ok(Some(mut req)) = phai_http::read_request_head(&mut r, &lim) else { return };
    let _ = phai_http::read_request_body(&mut r, &mut req, &lim);
    let _ = phs::secure::check_origin(&req);
    let _ = phs::secure::is_https(&req);
    for name in ["phs_csrf", "__Host-phs_csrf", "phs_session"] {
        if let Some(c) = req.cookie(name) {
            assert!(!c.contains([';', '\r', '\n']), "a cookie value with ; or a line break: {c:?}");
        }
    }
    let _ = req.form();
    path_promises(&req.path);
}

// ---- FastCGI: records, params, the request made of them -----------------------------------------

struct Duplex<'a> {
    r: Cursor<&'a [u8]>,
    w: Vec<u8>,
}

impl Read for Duplex<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.r.read(buf)
    }
}

impl Write for Duplex<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.w.len() < 1 << 20 {
            self.w.extend_from_slice(buf);
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn fastcgi_seeds() -> Vec<Vec<u8>> {
    let p = [("REQUEST_METHOD", "POST"), ("REQUEST_URI", "/login?x=1"), ("HTTP_HOST", "a"), ("HTTPS", "on"), ("HTTP_X_FORWARDED_PROTO", "https"), ("CONTENT_TYPE", "application/x-www-form-urlencoded")];
    vec![
        phs::fastcgi::request_bytes(1, false, &[("REQUEST_METHOD", "GET"), ("REQUEST_URI", "/")], b""),
        phs::fastcgi::request_bytes(1, true, &p, b"name=x&_csrf=t"),
        phs::fastcgi::request_bytes(65535, true, &[("SCRIPT_NAME", "/%E0%B8%AA"), ("QUERY_STRING", "a=%ZZ")], &[0u8; 300]),
    ]
}

fn fastcgi(data: &[u8]) {
    let mut d = Duplex { r: Cursor::new(data), w: Vec::new() };
    for _ in 0..8 {
        match phs::fastcgi::read_request(&mut d, 1 << 16, 1 << 14) {
            Ok(Some(inc)) => {
                let _ = phs::secure::check_origin(&inc.request);
                let _ = inc.request.form();
                path_promises(&inc.request.path);
            }
            _ => return,
        }
    }
    let _ = phs::fastcgi::read_pairs(data);
}

// ---- multipart: the first line is the boundary, the rest the body ---------------------------------

fn multipart_seeds() -> Vec<Vec<u8>> {
    b(&[
        "XyZ\n--XyZ\r\nContent-Disposition: form-data; name=\"_csrf\"\r\n\r\nt\r\n--XyZ\r\nContent-Disposition: form-data; name=\"f\"; filename=\"../../a.txt\"\r\nContent-Type: text/plain\r\n\r\nhello\r\n--XyZ--\r\n",
        "b\n--b\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n--b\r\nContent-Disposition: form-data; name=\"f\"; filename=\"C:\\\\x\\\\con.txt\"\r\n\r\n\r\n--b--",
        "multipart/form-data; boundary=\"q q\"\n--q q\r\nContent-Disposition: form-data; name=\"x\\\"y\"\r\n\r\nv\r\n--q q--\r\n",
    ])
}

fn multipart(data: &[u8]) {
    let nl = data.iter().position(|&c| c == b'\n').unwrap_or(data.len());
    let first = String::from_utf8_lossy(&data[..nl]).into_owned();
    let body = data.get(nl + 1..).unwrap_or(&[]);
    let boundary = phs::upload::boundary(&first).unwrap_or(first.clone());
    let dir = place().join("uploads");
    // with a gate: no file is written before the token
    let before = std::fs::read_dir(&dir).map(|r| r.count()).unwrap_or(0);
    if let Some((fields, files)) = phs::upload::parse_gated(body, &boundary, &dir, Some("gate-token-0123")) {
        assert!(files.is_empty() || fields.iter().any(|(n, v)| n == "_csrf" && v == "gate-token-0123"), "a file came through a closed gate");
    } else {
        assert_eq!(std::fs::read_dir(&dir).map(|r| r.count()).unwrap_or(0), before, "a refused form left a file behind");
    }
    if let Some((_, files)) = phs::upload::parse(body, &boundary, &dir) {
        for f in &files {
            let name = f.filename.clone();
            assert!(!name.is_empty() && !name.contains(['/', '\\', ':']) && !name.starts_with('.') && name.len() <= 255, "{name:?}");
        }
    }
    let n = phs::upload::safe_filename(&first);
    assert!(!n.contains(['/', '\\', ':']) && !n.starts_with('.'), "{n:?}");
}

// ---- paths: decoding, routes, public files ---------------------------------------------------

fn path_seeds() -> Vec<Vec<u8>> {
    b(&["/", "/product/7", "/product/new", "/%E0%B8%AA%E0%B8%B4%E0%B8%99%E0%B8%84%E0%B9%89%E0%B8%B2", "/css/site.css", "/%2e%2e/secret.txt", "/css/..%2f..%2fsecret.txt", "//css//site.css/", "/.env", "/ไผ่.txt", "/con.txt", "/a%00b", "/%c0%ae%c0%ae/"])
}

fn path(data: &[u8]) {
    path_promises(&String::from_utf8_lossy(data));
}

/// What a decoded path and the files under public/ promise, for any path a visitor sends.
fn path_promises(raw: &str) {
    let Some(p) = phs::route::decode_path(raw) else { return };
    assert!(p.starts_with('/'), "{p:?}");
    for seg in p.split('/').skip(1) {
        assert!(seg != "." && seg != ".." && !seg.contains(['\0', '\\']), "{raw:?} decoded to {p:?}");
    }
    assert_eq!(phs::route::decode_path(&phs::route::encode_path(&p)).as_deref(), Some(p.as_str()), "encode then decode changed {p:?}");
    let _ = phs::route::find(ROUTES, &p);
    let public = place().join("public");
    if let Some((mut f, full)) = phs::files::public_file(&public, &p) {
        let real = full.canonicalize().expect("a sent file is there");
        assert!(real.starts_with(public.canonicalize().unwrap()), "{p:?} sent {}", real.display());
        assert!(!full.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.')), "a dot file sent: {p:?}");
        let mut got = Vec::new();
        let _ = f.read_to_end(&mut got);
        assert!(got != b"no" && got != b"SECRET", "{p:?} reached a secret");
    }
}

// ---- escaping: text, attributes, URLs, JSON in <script> -------------------------------------------

fn escape_seeds() -> Vec<Vec<u8>> {
    b(&["<script>alert(1)</script>", "\"><img src=x onerror=alert(1)>", "javascript:alert(1)", " \t\nJaVa\tScRiPt:x", "</script><!--", "\u{2028}\u{2029}", "ส&amp;<b>", "data:text/html,x", "&#x3c;"])
}

fn escape(data: &[u8]) {
    let s = String::from_utf8_lossy(data);
    let t = phs::esc::text(&s);
    assert!(!t.contains(['<', '>', '"', '\'']), "text escaping left a quote or bracket: {t:?}");
    let mut j = String::new();
    phs::esc::json_string(&s, &mut j);
    let lower = j.to_ascii_lowercase();
    assert!(!j.contains(['<', '>', '\u{2028}', '\u{2029}']) && !lower.contains("</script") && !lower.contains("<!--"), "JSON can leave its <script>: {j:?}");
    if phs::esc::url_allowed(&s) {
        let scheme: String = s.trim_start_matches(|c: char| c <= ' ').chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')).collect::<String>().to_ascii_lowercase();
        for bad in ["javascript:", "vbscript:", "data:"] {
            assert!(!scheme.starts_with(bad), "{s:?} allowed as a URL");
        }
    }
}

// ---- the compiler: any page text, never a panic -----------------------------------------------

fn compile_seeds() -> Vec<Vec<u8>> {
    b(&[
        "<?phs let a = 1; ?><p><?= a ?></p>",
        "<form method=post action=\"<?= u ?>\"><script>let x = <?= j ?>;</script></form>",
        "<?phs match x { Some(v) => { ?><b><?= v ?></b><?phs } None => {} } ?>",
        "<a href=\"<?= u ?>\" title='<?= t ?>' onclick=\"<?= bad ?>\">x</a><style><?= css ?></style>",
        "<?raw h ?><?# comment ?><?= \"?>\" ?><!-- <?= c ?> --><textarea><?= t ?></textarea>",
        "<meta http-equiv=refresh content=\"<?= u ?>\"><svg><script><?= x ?></script></svg><iframe srcdoc=\"<?= s ?>\">",
    ])
}

fn compile(data: &[u8]) {
    let s = String::from_utf8_lossy(data);
    for kind in [phs_compile::page::FileKind::Page, phs_compile::page::FileKind::Part, phs_compile::page::FileKind::Layout] {
        let _ = phs_compile::page::parse(&s, kind);
    }
}

// ---- phs.toml and a site's settings ------------------------------------------------------------

fn toml_seeds() -> Vec<Vec<u8>> {
    b(&["# ร้านไผ่\nname = \"ร้านไผ่\"\nlisten = \"127.0.0.1:9001\"\nthreads = 8\nfastcgi = true\n", "a = \"\\u0e44 \\\" # x\"\nb = 1_000\nc = -0\n[x]\nd = 'q'\n", "trust_proxy = \"127.0.0.1,::1\"\n= 1\nx = \n"])
}

fn toml(data: &[u8]) {
    let s = String::from_utf8_lossy(data);
    if let Ok(c) = crate::conf::Conf::parse(&s, "fuzz.toml") {
        let _ = c.str("name");
        let _ = c.int("threads");
        let _ = c.bool("fastcgi");
        let q = crate::conf::quote(&s);
        let back = crate::conf::Conf::parse(&format!("x = {q}\n"), "q.toml").expect("a quoted value reads back");
        assert_eq!(back.str("x").ok().flatten().as_deref(), Some(&*s), "quote then read changed the value");
    }
}

// ---- .phsa: a ustar archive from elsewhere, unpacked ---------------------------------------------

fn phsa_seeds() -> Vec<Vec<u8>> {
    let mut seeds = Vec::new();
    let mut one = |files: &[(&str, &[u8])]| {
        let mut out = Vec::new();
        {
            let mut w = phai_tar::Writer::new(&mut out);
            for (name, body) in files {
                let mut h = phai_tar::Header::new(name.as_bytes().to_vec(), phai_tar::Kind::File);
                h.size = body.len() as u64;
                h.mode = 0o644;
                let _ = w.member(&h, body);
            }
            let _ = w.finish();
        }
        seeds.push(out);
    };
    one(&[("phsa.toml", b"name = \"x\"\nversion = \"1\"\ntarget = \"x86_64-unknown-linux-musl\"\nprogram = \"site\"\n"), ("site", b"\x7fELF"), ("public/a.css", b"p{}")]);
    one(&[("phsa.toml", b"name = \"x\"\n"), ("../escape.txt", b"no"), ("/etc/abs", b"no"), ("public/../../x", b"no")]);
    seeds
}

fn phsa(data: &[u8]) {
    let root = place().join(format!("phsa-{:?}", std::thread::current().id()).replace(['(', ')'], ""));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::create_dir_all(&root);
    let file = root.join("in.phsa");
    if std::fs::write(&file, data).is_err() {
        return;
    }
    let _ = crate::phsa::read_info(&file);
    let dest = root.join("site");
    let _ = crate::phsa::unpack(&file, &dest);
    // nothing may be written beside the folder it was unpacked into
    let names: Vec<String> = std::fs::read_dir(&root).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    for n in &names {
        assert!(n == "in.phsa" || n == "site", "unpacking wrote {n:?} outside its folder");
    }
    let top: Vec<String> = std::fs::read_dir(place()).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    for n in &top {
        assert!(n == "public" || n == "secret.txt" || n == "uploads" || n.starts_with("phsa-"), "unpacking wrote {n:?} far outside its folder");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every seed passes its own reader (the promises hold for what is known good and known bad),
    /// and every input fuzzing ever found (found/NAME-*.bin) stays fixed.
    #[test]
    fn seeds_and_found() {
        for t in all() {
            for s in (t.seeds)() {
                (t.run)(&s);
            }
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("found");
            for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with(&format!("{}-", t.name)) {
                    (t.run)(&std::fs::read(e.path()).unwrap());
                }
            }
        }
    }
}
