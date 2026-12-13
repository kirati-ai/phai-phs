//! Signed `.phsa` (docs/blueprint.md 6.1, p4): only the owner's code runs.
//!
//! - `phs key new NAME [DIR]` makes `NAME.key` (the secret, 0600) and `NAME.pub` (to give to
//!   the machines that run the site, in `/etc/phs/keys/`).
//! - `phs pack --sign NAME.key` puts `phsa.sig` first in the archive: Ed25519 (phai-crypto,
//!   RFC 8032) over `phs-phsa-sig-1\0` and the SHA-512 of every byte after that member. It is
//!   still one ustar file that any `tar tf` lists.
//! - `phs serve` with keys in `/etc/phs/keys/` runs only a `.phsa` signed by one of them: one
//!   unsigned, signed by another key, or changed in a single byte is refused and the log says
//!   why. With no key there, an unsigned one still runs, and the log says so at every version.
//!
//! What if: the signature member is moved, doubled or made long (refused: it must be the first
//! member, alone in one block); someone swaps the file between the check and the unpacking
//! (`phs serve` copies it into its own state folder first and checks and unpacks that copy); a
//! key file is read by others (made 0600, never written over); a `.pub` is malformed (that key
//! is skipped and said, the others still count).

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const DOMAIN: &[u8] = b"phs-phsa-sig-1\0";
/// A tar header and one block of data: where the signed bytes start.
const SIGNED_FROM: usize = 1024;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex<const N: usize>(s: &str) -> Option<[u8; N]> {
    let s = s.trim();
    if s.len() != N * 2 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; N];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

/// `phs key new NAME [DIR]`: the two files, never over ones that are there.
pub fn new_key(name: &str, dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    if name.is_empty() || name.contains(['/', '\\', '.', ' ']) {
        return Err(format!("ชื่อกุญแจ {name:?} ใช้ไม่ได้ / bad key name"));
    }
    let mut seed = [0u8; 32];
    phs::secure::random(&mut seed);
    let public = phai_crypto::ed25519::public_key(&seed);
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let key = dir.join(format!("{name}.key"));
    let pubf = dir.join(format!("{name}.pub"));
    if pubf.exists() {
        return Err(format!("{} มีอยู่แล้ว / is there already", pubf.display()));
    }
    let mut f = phs::secure::private_file(&key).map_err(|e| format!("{}: {e} (มีอยู่แล้ว? / there already?)", key.display()))?;
    // the seed and its text wiped once written (Fable's review F-23)
    let mut text = format!("# ภาษาไผ่ · PHS signing key: keep it secret, never copy it to a server\nphs-key 1 {} {name}\n", hex(&seed)).into_bytes();
    phai_crypto::zeroize(&mut seed);
    let wrote = f.write_all(&text);
    phai_crypto::zeroize(&mut text);
    wrote.map_err(|e| e.to_string())?;
    fs::write(&pubf, format!("phs-pub 1 {} {name}\n", hex(&public))).map_err(|e| format!("{}: {e}", pubf.display()))?;
    Ok((key, pubf))
}

fn read_seed(key: &Path) -> Result<([u8; 32], String), String> {
    let mut text = fs::read(key).map_err(|e| format!("{}: {e}", key.display()))?;
    let mut found = None;
    for line in String::from_utf8_lossy(&text).lines() {
        let p: Vec<&str> = line.split_whitespace().collect();
        if p.len() >= 3 && p[0] == "phs-key" && p[1] == "1" {
            if let Some(seed) = unhex::<32>(p[2]) {
                found = Some((seed, p.get(3).unwrap_or(&"").to_string()));
                break;
            }
        }
    }
    // the file's text holds the seed too: wiped before it is let go (Fable's review F-23)
    phai_crypto::zeroize(&mut text);
    found.ok_or_else(|| format!("{}: ไม่ใช่กุญแจของ phs / not a phs key", key.display()))
}

/// One `.pub`: the key and its name.
pub fn read_pub(text: &str) -> Option<([u8; 32], String)> {
    let p: Vec<&str> = text.split_whitespace().collect();
    if p.len() >= 3 && p[0] == "phs-pub" && p[1] == "1" {
        return Some((unhex::<32>(p[2])?, p.get(3).unwrap_or(&"").to_string()));
    }
    None
}

/// Every key in `dir/*.pub`, and a line for each file that is not one.
pub fn keys(dir: &Path) -> (Vec<([u8; 32], String)>, Vec<String>) {
    let mut keys = Vec::new();
    let mut bad = Vec::new();
    let Ok(rd) = fs::read_dir(dir) else { return (keys, bad) };
    let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "pub")).collect();
    files.sort();
    for f in files {
        match fs::read_to_string(&f).ok().as_deref().and_then(read_pub) {
            Some(k) => keys.push(k),
            None => bad.push(format!("{}: ไม่ใช่กุญแจสาธารณะของ phs ข้ามไป / not a phs public key, skipped", f.display())),
        }
    }
    (keys, bad)
}

fn digest_from(f: &mut fs::File) -> io::Result<[u8; 64]> {
    let mut h = phai_crypto::sha512::Sha512::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finish())
}

fn message(digest: &[u8; 64]) -> Vec<u8> {
    let mut m = DOMAIN.to_vec();
    m.extend_from_slice(digest);
    m
}

/// Signs an unsigned `.phsa` in place (through a file beside it, renamed when whole).
pub fn sign(phsa: &Path, key: &Path) -> Result<String, String> {
    let (mut seed, name) = read_seed(key)?;
    let r = sign_with(phsa, &seed, &name);
    phai_crypto::zeroize(&mut seed);
    r
}

fn sign_with(phsa: &Path, seed: &[u8; 32], name: &str) -> Result<String, String> {
    let at = |e: &dyn std::fmt::Display| format!("{}: {e}", phsa.display());
    let mut f = fs::File::open(phsa).map_err(|e| at(&e))?;
    if signature_block(&mut f).map_err(|e| at(&e))?.is_some() {
        return Err(at(&"ลงนามไว้แล้ว / signed already"));
    }
    let mut f = fs::File::open(phsa).map_err(|e| at(&e))?;
    let digest = digest_from(&mut f).map_err(|e| at(&e))?;
    let sig = phai_crypto::ed25519::sign(&seed, &message(&digest));
    let public = phai_crypto::ed25519::public_key(&seed);
    let text = format!("phs-sig 1\nkey {} {name}\nsig {}\n", hex(&public), hex(&sig));
    let mut head = Vec::new();
    {
        let mut w = phai_tar::Writer::new(&mut head);
        let mut h = phai_tar::Header::new(b"phsa.sig".to_vec(), phai_tar::Kind::File);
        h.size = text.len() as u64;
        h.mode = 0o644;
        w.member(&h, text.as_bytes()).map_err(|e| at(&e))?;
        w.finish().map_err(|e| at(&e))?; // pads the member's block (and adds the end, cut below)
    }
    // the writer's end blocks are not part of a member: only the header and its one block
    if head.len() < SIGNED_FROM {
        return Err(at(&"phai-tar wrote a short member"));
    }
    head.truncate(SIGNED_FROM);
    let tmp = phsa.with_extension("phsa.signing");
    let made = (|| -> io::Result<()> {
        let mut out = io::BufWriter::new(fs::File::create(&tmp)?);
        out.write_all(&head)?;
        io::copy(&mut fs::File::open(phsa)?, &mut out)?;
        out.into_inner().map_err(|e| e.into_error())?.sync_all()
    })();
    if let Err(e) = made {
        let _ = fs::remove_file(&tmp);
        return Err(at(&e));
    }
    fs::rename(&tmp, phsa).map_err(|e| at(&e))?;
    Ok(name.to_string())
}

/// The text of `phsa.sig` when it is the archive's first member, alone in its block.
fn signature_block(f: &mut fs::File) -> io::Result<Option<String>> {
    let mut first = [0u8; SIGNED_FROM];
    let mut got = 0;
    while got < first.len() {
        let n = f.read(&mut first[got..])?;
        if n == 0 {
            break;
        }
        got += n;
    }
    if got < SIGNED_FROM {
        return Ok(None);
    }
    let mut r = phai_tar::Reader::new(&first[..]);
    let Ok(Some(h)) = r.next_header() else { return Ok(None) };
    if h.path != b"phsa.sig" {
        return Ok(None);
    }
    if h.size == 0 || h.size > 512 || h.kind != phai_tar::Kind::File {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "phsa.sig ผิดรูป / a malformed phsa.sig"));
    }
    let mut text = String::new();
    (&mut r).take(512).read_to_string(&mut text).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "phsa.sig is not text"))?;
    Ok(Some(text))
}

/// Who signed `phsa`, checked against `keys`: the key's name, or why it may not run.
/// `Ok(None)`: not signed (the caller decides whether that may run).
pub fn check(phsa: &Path, keys: &[([u8; 32], String)]) -> Result<Option<String>, String> {
    let at = |e: &dyn std::fmt::Display| format!("{}: {e}", phsa.display());
    let mut f = fs::File::open(phsa).map_err(|e| at(&e))?;
    let Some(text) = signature_block(&mut f).map_err(|e| at(&e))? else { return Ok(None) };
    let mut key = None;
    let mut sig = None;
    if text.lines().next() != Some("phs-sig 1") {
        return Err(at(&"phsa.sig รุ่นที่ไม่รู้จัก / a phsa.sig of a kind this phs does not know"));
    }
    for line in text.lines().skip(1) {
        let p: Vec<&str> = line.split_whitespace().collect();
        match p.as_slice() {
            ["key", k, ..] => key = unhex::<32>(k),
            ["sig", s] => sig = unhex::<64>(s),
            _ => {}
        }
    }
    let (Some(key), Some(sig)) = (key, sig) else { return Err(at(&"phsa.sig ผิดรูป / a malformed phsa.sig")) };
    let Some((_, name)) = keys.iter().find(|(k, _)| *k == key) else {
        return Err(at(&format!("ลงนามด้วยกุญแจที่เครื่องนี้ไม่รู้จัก ({}) / signed by a key this machine does not know", &hex(&key)[..16])));
    };
    // the signed bytes: everything after the signature's block, read from this same handle
    let digest = digest_from(&mut f).map_err(|e| at(&e))?;
    if !phai_crypto::ed25519::verify(&key, &message(&digest), &sig) {
        return Err(at(&"ลายเซ็นไม่ตรง: ไฟล์ถูกแก้หลังลงนาม / the signature does not match: changed after signing"));
    }
    Ok(Some(name.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("phs-sign-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn a_phsa(d: &Path) -> PathBuf {
        let site = d.join("site");
        fs::create_dir_all(site.join("public")).unwrap();
        fs::write(site.join("public/a.css"), "p{}").unwrap();
        let program = d.join("prog");
        fs::write(&program, b"\x7fELF program").unwrap();
        let out = d.join("x.phsa");
        let info = crate::phsa::Info { name: "x".into(), arch: std::env::consts::ARCH.into(), os: std::env::consts::OS.into(), built: 1, build: String::new(), pages: Vec::new() };
        crate::phsa::pack(&site, &program, &info, &out).unwrap();
        out
    }

    #[test]
    fn signed_runs_changed_does_not() {
        let d = scratch("one");
        let (key, pubf) = new_key("owner", &d.join("keys")).unwrap();
        assert!(new_key("owner", &d.join("keys")).is_err(), "never over a key that is there");
        let (other, _) = new_key("other", &d.join("other")).unwrap();
        let keys = vec![read_pub(&fs::read_to_string(&pubf).unwrap()).unwrap()];
        let phsa = a_phsa(&d);
        assert_eq!(check(&phsa, &keys).unwrap(), None, "unsigned");
        assert_eq!(sign(&phsa, &key).unwrap(), "owner");
        assert!(sign(&phsa, &key).is_err(), "signed twice");
        assert_eq!(check(&phsa, &keys).unwrap().as_deref(), Some("owner"));
        // still a .phsa: it reads and unpacks
        assert_eq!(crate::phsa::read_info(&phsa).unwrap().name, "x");
        crate::phsa::unpack(&phsa, &d.join("out")).unwrap();
        assert!(d.join("out/public/a.css").exists());
        // one byte changed anywhere after the signature: refused
        let bytes = fs::read(&phsa).unwrap();
        for at in [SIGNED_FROM, SIGNED_FROM + 700, bytes.len() / 2, bytes.len() - 1] {
            let mut b = bytes.clone();
            b[at] ^= 1;
            let bad = d.join(format!("bad-{at}.phsa"));
            fs::write(&bad, &b).unwrap();
            assert!(check(&bad, &keys).is_err(), "byte {at} changed and still accepted");
        }
        // a byte added at the end, or the signature changed
        let mut b = bytes.clone();
        b.push(0);
        fs::write(d.join("longer.phsa"), &b).unwrap();
        assert!(check(&d.join("longer.phsa"), &keys).is_err());
        let text = String::from_utf8_lossy(&bytes[512..SIGNED_FROM]).into_owned();
        for at in [512 + 8, 512 + text.find("\nsig ").unwrap() + 5, 512 + text.find("\nkey ").unwrap() + 5] {
            let mut b = bytes.clone();
            b[at] = if b[at] == b'0' { b'1' } else { b'0' };
            fs::write(d.join("sig.phsa"), &b).unwrap();
            assert!(check(&d.join("sig.phsa"), &keys).is_err(), "the signature member changed at {at}");
        }
        // signed by a key this machine does not know
        let p2 = a_phsa(&scratch("two"));
        sign(&p2, &other).unwrap();
        assert!(check(&p2, &keys).unwrap_err().contains("does not know"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn keys_skip_what_is_not_one() {
        let d = scratch("keys");
        new_key("a", &d).unwrap();
        fs::write(d.join("junk.pub"), "not a key").unwrap();
        let (k, bad) = keys(&d);
        assert_eq!((k.len(), bad.len()), (1, 1));
        let _ = fs::remove_dir_all(&d);
    }
}
