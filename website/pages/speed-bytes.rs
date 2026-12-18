//! GET /speed-bytes?n=BYTES: bytes for the internet speed test on /speed (the owner, 2026-12-18:
//! "วัดความเร็วอินเตอร์เน็ตได้ด้วยยิ่งดี", "วัด download/upload ไปด้วยเลย"). The visitor's browser
//! downloads them and divides by the time. POST /speed-bytes: the browser sends bytes up (each
//! piece under phs's 1 MiB body limit, and nginx's, so nothing is loosened), the answer says how
//! many came and nothing is kept. The POST passes phs's CSRF check like any form (`X-CSRF-Token`). What if: no `n`, a word, 0, a huge number (256 KiB when unreadable, never past 8 MiB, so one
//! request is no lever to empty the server's bandwidth; the per-address limits of phs hold the rest);
//! a cache or a proxy squeezes them (not compressible: xorshift bytes, `no-store`, `no-transform`).
use crate::phs_site::prelude::*;

/// The most one request gets.
pub const MAX: usize = 8 << 20;

pub fn get(req: &Request, _db: &Db) -> Result<Reply> {
    let n = req.query("n").and_then(|v| v.parse::<usize>().ok()).filter(|n| *n > 0).unwrap_or(256 << 10).min(MAX);
    let mut r = Reply::status(200).with("Content-Type", "application/octet-stream").with("Cache-Control", "no-store, no-transform");
    r.body = phs::Body::Bytes(noise(n));
    Ok(r)
}

pub fn post(req: &Request, _db: &Db) -> Result<Reply> {
    let r = Reply::text(req.body().len().to_string()).with("Cache-Control", "no-store");
    Ok(r)
}

/// `n` bytes no compressor can shrink (xorshift64*, a fixed seed: the same every time, cheap).
pub fn noise(n: usize) -> Vec<u8> {
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut out = Vec::with_capacity(n + 8);
    while out.len() < n {
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        out.extend_from_slice(&x.wrapping_mul(0x2545_F491_4F6C_DD1D).to_le_bytes());
    }
    out.truncate(n);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_many_as_asked_within_bounds() {
        let size = |q: &str| match get(&Request::get(&format!("/speed-bytes{q}")), &()).unwrap().body {
            phs::Body::Bytes(b) => b.len(),
            _ => panic!("not bytes"),
        };
        assert_eq!(size("?n=1000"), 1000);
        assert_eq!(size(""), 256 << 10);
        assert_eq!(size("?n=abc"), 256 << 10);
        assert_eq!(size("?n=0"), 256 << 10);
        assert_eq!(size("?n=-5"), 256 << 10);
        assert_eq!(size("?n=999999999999"), MAX);
        // not compressible: no byte value takes much more than its share
        let b = noise(1 << 16);
        let mut count = [0usize; 256];
        b.iter().for_each(|&c| count[c as usize] += 1);
        assert!(count.iter().all(|&c| c < 512), "{:?}", count.iter().max());
    }
}
