//! RSA signature verification, from RFC 8017: RSASSA-PKCS1-v1_5 (8.2.2, EMSA-PKCS1-v1_5 in 9.2)
//! and RSASSA-PSS (8.1.2, EMSA-PSS in 9.1.2, MGF1 in B.2.1), with SHA-256, SHA-384 and SHA-512.
//! What certificates are signed with, and TLS 1.3's rsa_pss_rsae_* (RFC 8446 4.2.3).

use crate::bignum::{self, cmp, from_be, to_be, Mont};
use crate::sha512::{sha384, Sha512};
use crate::Sha256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hash {
    Sha256,
    Sha384,
    Sha512,
}

impl Hash {
    pub fn digest(self, data: &[u8]) -> Vec<u8> {
        match self {
            Hash::Sha256 => Sha256::digest(data).to_vec(),
            Hash::Sha384 => sha384(data).to_vec(),
            Hash::Sha512 => Sha512::digest(data).to_vec(),
        }
    }

    /// The DER DigestInfo prefix (RFC 8017 9.2 note 1).
    fn prefix(self) -> &'static [u8] {
        match self {
            Hash::Sha256 => &[0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01, 0x05, 0x00, 0x04, 0x20],
            Hash::Sha384 => &[0x30, 0x41, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x02, 0x05, 0x00, 0x04, 0x30],
            Hash::Sha512 => &[0x30, 0x51, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x03, 0x05, 0x00, 0x04, 0x40],
        }
    }
}

/// A public key: modulus and public exponent, big-endian.
#[derive(Debug, Clone)]
pub struct PublicKey {
    pub n: Vec<u8>,
    pub e: Vec<u8>,
}

impl PublicKey {
    fn k(&self) -> usize {
        self.n.iter().skip_while(|&&b| b == 0).count()
    }

    /// The public exponent, leading zeros dropped, when it is one a key may have: odd and at
    /// least 3 (RFC 8017 3.1: 3 <= e <= n - 1), at most 256 bits (FIPS 186-5 5.4: e < 2^256).
    /// e = 1 would make every well-formed block a valid signature; a huge e would cost a long
    /// exponentiation.
    fn exponent(&self) -> Option<&[u8]> {
        let e = &self.e[self.e.iter().position(|&b| b != 0)?..];
        if e.len() > 32 || e[e.len() - 1] & 1 == 0 || (e.len() == 1 && e[0] < 3) {
            return None;
        }
        Some(e)
    }

    /// RSAVP1: s^e mod n as k bytes (None when s >= n or the key is not usable).
    fn open(&self, sig: &[u8]) -> Option<Vec<u8>> {
        let k = self.k();
        if sig.len() != k || k < 128 || k > 1024 {
            return None;
        }
        // e has at most 32 bytes and n at least 128, so e < n too
        let e = self.exponent()?;
        let limbs = k.div_ceil(4);
        let n = from_be(&self.n, limbs)?;
        if n[0] & 1 == 0 {
            return None;
        }
        let s = from_be(sig, limbs)?;
        if cmp(&s, &n) != std::cmp::Ordering::Less {
            return None;
        }
        let m = Mont::new(n);
        let em = m.from(&m.pow(&m.to(&s), e));
        Some(to_be(&em, k))
    }

    /// RSASSA-PKCS1-v1_5 verification.
    pub fn verify_pkcs1(&self, hash: Hash, msg: &[u8], sig: &[u8]) -> bool {
        let Some(em) = self.open(sig) else { return false };
        let k = em.len();
        let t: Vec<u8> = hash.prefix().iter().copied().chain(hash.digest(msg)).collect();
        if k < t.len() + 11 {
            return false;
        }
        let mut want = vec![0x00, 0x01];
        want.resize(k - t.len() - 1, 0xff);
        want.push(0x00);
        want.extend_from_slice(&t);
        want == em
    }

    /// RSASSA-PSS verification, MGF1 with the same hash, salt as long as the hash (as TLS 1.3 and
    /// the common certificate profiles use).
    pub fn verify_pss(&self, hash: Hash, msg: &[u8], sig: &[u8]) -> bool {
        let Some(em_full) = self.open(sig) else { return false };
        let nbits = {
            let n = &self.n[self.n.iter().position(|&b| b != 0).unwrap_or(0)..];
            n.len() * 8 - n[0].leading_zeros() as usize
        };
        let em_bits = nbits - 1;
        let em_len = em_bits.div_ceil(8);
        let em = &em_full[em_full.len() - em_len..];
        if em_full.len() > em_len && em_full[..em_full.len() - em_len].iter().any(|&b| b != 0) {
            return false;
        }
        let h_len = hash.digest(&[]).len();
        let s_len = h_len;
        if em_len < h_len + s_len + 2 || em[em_len - 1] != 0xbc {
            return false;
        }
        let (masked, rest) = em.split_at(em_len - h_len - 1);
        let h = &rest[..h_len];
        let top = 8 * em_len - em_bits;
        if top > 0 && masked[0] >> (8 - top) != 0 {
            return false;
        }
        // MGF1(H, len)
        let mut mask = Vec::new();
        let mut c = 0u32;
        while mask.len() < masked.len() {
            let mut x = h.to_vec();
            x.extend_from_slice(&c.to_be_bytes());
            mask.extend(hash.digest(&x));
            c += 1;
        }
        let mut db: Vec<u8> = masked.iter().zip(&mask).map(|(a, b)| a ^ b).collect();
        if top > 0 {
            db[0] &= 0xff >> top;
        }
        let ps = db.len() - s_len - 1;
        if db[..ps].iter().any(|&b| b != 0) || db[ps] != 1 {
            return false;
        }
        let salt = &db[ps + 1..];
        let mut m2 = vec![0u8; 8];
        m2.extend(hash.digest(msg));
        m2.extend_from_slice(salt);
        hash.digest(&m2) == h
    }
}

/// A private key: the public half and the primes (big-endian), with d = e^-1 mod (p-1)(q-1).
/// From phai-os's rsa.rs (2026-12-14), its signing and reading; keys are not made here.
#[derive(Clone)]
pub struct PrivateKey {
    pub n: Vec<u8>,
    pub e: Vec<u8>,
    pub d: Vec<u8>,
    pub p: Vec<u8>,
    pub q: Vec<u8>,
}

impl std::fmt::Debug for PrivateKey {
    /// Never the secret parts in a log.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PrivateKey({} bits)", self.n.len() * 8)
    }
}

impl Drop for PrivateKey {
    /// The secret parts wiped (as this crate's Limbs are).
    fn drop(&mut self) {
        crate::wipe(&mut self.d);
        crate::wipe(&mut self.p);
        crate::wipe(&mut self.q);
    }
}

impl PrivateKey {
    pub fn public(&self) -> PublicKey {
        PublicKey { n: self.n.clone(), e: self.e.clone() }
    }

    /// RSASSA-PKCS1-v1_5 signing (RFC 8017 8.2.1). The message representative m is blinded
    /// (m r^e, then times r^-1) with r from `rand`, and the signature is checked with the public
    /// key before it is given (a fault never lets a wrong one out).
    pub fn sign_pkcs1(&self, hash: Hash, msg: &[u8], rand: &mut dyn FnMut(&mut [u8])) -> Option<Vec<u8>> {
        let public = self.public();
        let k = public.k();
        let t: Vec<u8> = hash.prefix().iter().copied().chain(hash.digest(msg)).collect();
        if k < t.len() + 11 {
            return None;
        }
        let mut em = vec![0x00, 0x01];
        em.resize(k - t.len() - 1, 0xff);
        em.push(0x00);
        em.extend_from_slice(&t);
        let limbs = k.div_ceil(4);
        let n = from_be(&self.n, limbs)?;
        if n[0] & 1 == 0 {
            return None;
        }
        let m = Mont::new(n.clone());
        let msg_rep = m.to(&from_be(&em, limbs)?);
        // r: random below n, prime to n (it is, unless it shares p or q: then another)
        let mut buf = vec![0u8; k];
        // the primes at their own size: a modulus with high zero limbs would make reduce() crawl
        let p_l = bignum::trim(&from_be(&self.p, limbs)?);
        let q_l = bignum::trim(&from_be(&self.q, limbs)?);
        if p_l[0] & 1 == 0 || q_l[0] & 1 == 0 {
            return None;
        }
        let (mp, mq) = (Mont::new(p_l.clone()), Mont::new(q_l.clone()));
        let r = loop {
            rand(&mut buf);
            buf[0] &= 0x7f;
            let r = from_be(&buf, limbs)?;
            let r = m.reduce_long(&r);
            if bignum::bits(&r) > 64 && !bignum::is_zero(&mp.reduce_long(&r)) && !bignum::is_zero(&mq.reduce_long(&r)) {
                break m.to(&r);
            }
        };
        // r^-1 = r^(phi - 1) (Euler)
        let (mut p1, mut q1) = (bignum::trim(&p_l), bignum::trim(&q_l));
        bignum::sub_in(&mut p1, &[1]);
        bignum::sub_in(&mut q1, &[1]);
        let mut phi1 = bignum::mul(&p1, &q1);
        bignum::sub_in(&mut phi1, &[1]);
        let r_inv = m.pow(&r, &to_be(&phi1, phi1.len() * 4));
        let blinded = m.mul(&msg_rep, &m.pow(&r, &self.e));
        let s = m.mul(&m.pow(&blinded, &self.d), &r_inv);
        let sig = to_be(&m.from(&s), k);
        public.verify_pkcs1(hash, msg, &sig).then_some(sig)
    }

    /// RSAPrivateKey (RFC 8017 A.1.2) in DER: any of 2 primes (the CRT values unused).
    pub fn from_der(b: &[u8]) -> Option<PrivateKey> {
        let (body, rest) = der::take(b, 0x30)?;
        if !rest.is_empty() {
            return None;
        }
        let mut ints = Vec::new();
        let mut r = body;
        while !r.is_empty() {
            let (i, more) = der::take(r, 0x02)?;
            ints.push(der::unsigned(i));
            r = more;
        }
        if ints.len() != 9 || ints[0] != [0u8; 0] && ints[0] != [0u8] {
            return None;
        }
        let k = ints[1].len();
        if !(128..=1024).contains(&k) {
            return None;
        }
        let pad = |v: &[u8], len: usize| -> Option<Vec<u8>> { (v.len() <= len).then(|| [vec![0; len - v.len()], v.to_vec()].concat()) };
        Some(PrivateKey { n: ints[1].clone(), e: ints[2].clone(), d: pad(&ints[3], k)?, p: pad(&ints[4], k / 2)?, q: pad(&ints[5], k / 2)? })
    }

    /// PrivateKeyInfo (PKCS #8, RFC 5208 5: what `BEGIN PRIVATE KEY` holds) of rsaEncryption.
    pub fn from_pkcs8(b: &[u8]) -> Option<PrivateKey> {
        let (body, rest) = der::take(b, 0x30)?;
        if !rest.is_empty() {
            return None;
        }
        let (_version, r) = der::take(body, 0x02)?;
        let (alg, r) = der::take(r, 0x30)?;
        let (oid, _) = der::take(alg, 0x06)?;
        if oid != [0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01] {
            return None;
        }
        let (key, _) = der::take(r, 0x04)?;
        PrivateKey::from_der(key)
    }
}

/// Just enough DER (X.690) for the keys above (phai-os's).
mod der {
    /// An INTEGER's body as unsigned bytes (its sign byte dropped).
    pub fn unsigned(b: &[u8]) -> Vec<u8> {
        b[b.iter().position(|&x| x != 0).unwrap_or(b.len())..].to_vec()
    }

    /// One element with `tag`: its body and what follows. Lengths in the short or long form,
    /// at most 4 bytes of length, never past the end.
    pub fn take(b: &[u8], tag: u8) -> Option<(&[u8], &[u8])> {
        if b.len() < 2 || b[0] != tag {
            return None;
        }
        let (len, at) = if b[1] < 0x80 {
            (b[1] as usize, 2)
        } else {
            let k = (b[1] & 0x7f) as usize;
            if k == 0 || k > 4 || b.len() < 2 + k {
                return None;
            }
            (b[2..2 + k].iter().fold(0usize, |a, &x| a << 8 | x as usize), 2 + k)
        };
        let end = at.checked_add(len)?;
        (end <= b.len()).then(|| (&b[at..end], &b[end..]))
    }
}

#[cfg(test)]
mod private_tests {
    use super::*;

    fn unhex(s: &str) -> Vec<u8> {
        let s = s.trim();
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    /// A 2048-bit key PHP 8.2's openssl made (PKCS #8) and its RSA-SHA512 signature of a Thai
    /// message: PKCS #1 v1.5 is deterministic, so the signature made here is the same bytes, the
    /// blinding notwithstanding (whatever r comes).
    #[test]
    fn signs_as_openssl_signs() {
        let key = PrivateKey::from_pkcs8(&unhex(include_str!("../testdata/rsa-php-key.hex"))).expect("PHP's key read");
        let want = unhex(include_str!("../testdata/rsa-php-sig-sha512.hex"));
        let msg = "ไผ่ phai e-Tax".as_bytes();
        for seed in [1u8, 2, 3] {
            let mut ctr = 0u64;
            let mut rand = |buf: &mut [u8]| {
                for chunk in buf.chunks_mut(32) {
                    let mut x = vec![seed];
                    x.extend_from_slice(&ctr.to_be_bytes());
                    ctr += 1;
                    let h = crate::Sha256::digest(&x);
                    chunk.copy_from_slice(&h[..chunk.len()]);
                }
            };
            assert_eq!(key.sign_pkcs1(Hash::Sha512, msg, &mut rand).expect("signed"), want, "seed {seed}");
        }
        assert!(key.public().verify_pkcs1(Hash::Sha512, msg, &want));
        assert!(PrivateKey::from_pkcs8(b"\x30\x03\x02\x01\x00").is_none(), "cut short");
        assert!(format!("{key:?}").starts_with("PrivateKey(2048"), "no secret in a log");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 1024-bit odd modulus (not a real key: only open's checks are tested here).
    fn n() -> Vec<u8> {
        let mut n = vec![0xc5u8; 128];
        n[127] = 0x01;
        n
    }

    /// The PKCS#1 v1.5 block for `msg`, which is the signature itself when e = 1.
    fn block(k: usize, msg: &[u8]) -> Vec<u8> {
        let t: Vec<u8> = Hash::Sha256.prefix().iter().copied().chain(Hash::Sha256.digest(msg)).collect();
        let mut em = vec![0x00, 0x01];
        em.resize(k - t.len() - 1, 0xff);
        em.push(0x00);
        em.extend_from_slice(&t);
        em
    }

    #[test]
    fn exponent_one_cannot_forge() {
        let forged = block(128, b"pay 1000");
        for e in [vec![1u8], vec![0, 0, 1], vec![0], vec![], vec![2], vec![1, 0, 0]] {
            let key = PublicKey { n: n(), e: e.clone() };
            assert!(!key.verify_pkcs1(Hash::Sha256, b"pay 1000", &forged), "e = {e:?}");
        }
    }

    #[test]
    fn exponents_allowed_and_refused() {
        let key = |e: Vec<u8>| PublicKey { n: n(), e };
        assert!(key(vec![3]).exponent().is_some());
        assert!(key(vec![0, 1, 0, 1]).exponent().is_some(), "leading zeros are dropped");
        let mut big = vec![0xff; 32];
        big[31] = 0x01;
        assert!(key(big.clone()).exponent().is_some(), "256 bits");
        big.insert(0, 1);
        assert!(key(big).exponent().is_none(), "more than 256 bits");
        assert!(key(vec![0x01, 0x00]).exponent().is_none(), "even");
    }
}
