//! HMAC (RFC 2104, FIPS 198-1) with SHA-256 or SHA-384, and HKDF (RFC 5869): the key derivation
//! TLS 1.3 builds its whole key schedule on (RFC 8446 section 7.1), over the hash of the cipher
//! suite (SHA-384 for TLS_AES_256_GCM_SHA384). Also SHA-1 and SHA-512, and PBKDF2 (RFC 8018 5.2):
//! what a PKCS #12 file's key and MAC are made with (phs's openssl_pkcs12_read).

use crate::sha512::Sha512;
use crate::Sha256;

/// The hash a TLS 1.3 cipher suite runs its key schedule on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hash {
    Sha256,
    Sha384,
    /// Only where an old format asks for it (PKCS #12's MAC and PBKDF2's default PRF).
    Sha1,
    Sha512,
}

impl Hash {
    /// The digest's length in bytes.
    pub fn len(self) -> usize {
        match self {
            Hash::Sha256 => 32,
            Hash::Sha384 => 48,
            Hash::Sha1 => 20,
            Hash::Sha512 => 64,
        }
    }

    /// The block length HMAC pads its key to.
    fn block(self) -> usize {
        match self {
            Hash::Sha256 | Hash::Sha1 => 64,
            Hash::Sha384 | Hash::Sha512 => 128,
        }
    }

    pub fn digest(self, data: &[u8]) -> Vec<u8> {
        let mut d = Digest::new(self);
        d.update(data);
        d.finish()
    }
}

/// A hash being computed, of either kind (TLS 1.3's transcript hash).
#[derive(Clone)]
pub enum Digest {
    Sha256(Sha256),
    Sha384(Sha512),
    /// SHA-1's input, hashed at the end (only short inputs come: HMAC's blocks).
    Sha1(Vec<u8>),
    Sha512(Sha512),
}

impl Digest {
    pub fn new(h: Hash) -> Digest {
        match h {
            Hash::Sha256 => Digest::Sha256(Sha256::new()),
            Hash::Sha384 => Digest::Sha384(Sha512::new384()),
            Hash::Sha1 => Digest::Sha1(Vec::new()),
            Hash::Sha512 => Digest::Sha512(Sha512::new()),
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        match self {
            Digest::Sha256(s) => s.update(data),
            Digest::Sha384(s) => s.update(data),
            Digest::Sha1(b) => b.extend_from_slice(data),
            Digest::Sha512(s) => s.update(data),
        }
    }

    pub fn finish(self) -> Vec<u8> {
        match self {
            Digest::Sha256(s) => s.finish().to_vec(),
            Digest::Sha384(s) => s.finish()[..48].to_vec(),
            Digest::Sha1(mut b) => {
                let h = sha1(&b).to_vec();
                crate::zeroize(&mut b);
                h
            }
            Digest::Sha512(s) => s.finish().to_vec(),
        }
    }
}

/// SHA-1 (FIPS 180-4 6.1; phs's own, php::hash::sha1). Broken for signatures: only for the old
/// formats that name it.
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    let mut w = [0u32; 80];
    for block in msg.chunks(64) {
        for (t, c) in block.chunks(4).enumerate() {
            w[t] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for t in 16..80 {
            w[t] = (w[t - 3] ^ w[t - 8] ^ w[t - 14] ^ w[t - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (t, wt) in w.iter().enumerate() {
            let (f, k) = match t {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let tmp = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*wt);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e]) {
            *x = x.wrapping_add(y);
        }
    }
    crate::zeroize(&mut msg);
    let mut out = [0u8; 20];
    for (i, x) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

/// Most PBKDF2 iterations taken: a file asking more (a page held for hours) is refused.
pub const PBKDF2_MAX_ITERATIONS: u32 = 10_000_000;

/// PBKDF2 (RFC 8018 5.2) with HMAC over `h`: `len` bytes; None for no iterations or more than
/// [`PBKDF2_MAX_ITERATIONS`].
pub fn pbkdf2(h: Hash, password: &[u8], salt: &[u8], iterations: u32, len: usize) -> Option<Vec<u8>> {
    if iterations == 0 || iterations > PBKDF2_MAX_ITERATIONS {
        return None;
    }
    let mut out = Vec::with_capacity(len);
    let mut block = 1u32;
    while out.len() < len {
        let mut s = salt.to_vec();
        s.extend_from_slice(&block.to_be_bytes());
        let mut u = hmac(h, password, &s);
        let mut t = u.clone();
        for _ in 1..iterations {
            let next = hmac(h, password, &u);
            crate::zeroize(&mut u);
            u = next;
            for (x, y) in t.iter_mut().zip(&u) {
                *x ^= y;
            }
        }
        crate::zeroize(&mut u);
        let take = (len - out.len()).min(t.len());
        out.extend_from_slice(&t[..take]);
        crate::zeroize(&mut t);
        block += 1;
    }
    Some(out)
}

/// HMAC of `data` under `key` with the hash `h`.
pub fn hmac(h: Hash, key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut k = vec![0u8; h.block()];
    if key.len() > k.len() {
        let mut d = h.digest(key);
        k[..d.len()].copy_from_slice(&d);
        crate::zeroize(&mut d);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    // the key and its two pads are wiped before they are freed (the hashes wipe their own state)
    let mut ipad: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
    let mut opad: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
    crate::zeroize(&mut k);
    let mut inner = Digest::new(h);
    inner.update(&ipad);
    crate::zeroize(&mut ipad);
    inner.update(data);
    let ih = inner.finish();
    let mut outer = Digest::new(h);
    outer.update(&opad);
    crate::zeroize(&mut opad);
    outer.update(&ih);
    outer.finish()
}

/// HKDF-Extract with the hash `h` (an empty salt is a string of zeros as long as the hash).
pub fn hkdf_extract_with(h: Hash, salt: &[u8], ikm: &[u8]) -> Vec<u8> {
    if salt.is_empty() {
        hmac(h, &vec![0u8; h.len()], ikm)
    } else {
        hmac(h, salt, ikm)
    }
}

/// HKDF-Expand with the hash `h`: `len` bytes, at most 255 blocks (RFC 5869 2.3). More is the
/// caller's mistake: it panics rather than give fewer bytes than asked (Fable's review F-23).
pub fn hkdf_expand_with(h: Hash, prk: &[u8], info: &[u8], len: usize) -> Vec<u8> {
    assert!(len <= 255 * h.len(), "HKDF-Expand: at most 255 blocks ({} bytes)", 255 * h.len());
    let mut out = Vec::with_capacity(len + h.len()); // room for the last block: never moved
    let mut t: Vec<u8> = Vec::new();
    let mut i = 1u8;
    while out.len() < len && i != 0 {
        let mut m = Vec::with_capacity(t.len() + info.len() + 1); // never moved
        m.extend_from_slice(&t);
        m.extend_from_slice(info);
        m.push(i);
        crate::zeroize(&mut t);
        t = hmac(h, prk, &m);
        crate::zeroize(&mut m);
        out.extend_from_slice(&t);
        i = i.wrapping_add(1);
    }
    crate::zeroize(&mut t);
    // the bytes past `len` are key material too
    let cut = len.min(out.len());
    crate::zeroize(&mut out[cut..]);
    out.truncate(len);
    out
}

/// HMAC-SHA-256 of `data` under `key`.
pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        let mut d = Sha256::digest(key);
        k[..32].copy_from_slice(&d);
        crate::zeroize(&mut d);
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    // the key and its two pads are wiped (the hashes wipe their own state when dropped)
    let mut ipad = k.map(|b| b ^ 0x36);
    let mut opad = k.map(|b| b ^ 0x5c);
    crate::zeroize(&mut k);
    let mut inner = Sha256::new();
    inner.update(&ipad);
    crate::zeroize(&mut ipad);
    inner.update(data);
    let ih = inner.finish();
    let mut outer = Sha256::new();
    outer.update(&opad);
    crate::zeroize(&mut opad);
    outer.update(&ih);
    outer.finish()
}

/// HKDF-Extract (RFC 5869 2.2): the pseudorandom key from input keying material and a salt.
pub fn hkdf_extract(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    hmac_sha256(if salt.is_empty() { &[0u8; 32] } else { salt }, ikm)
}

/// HKDF-Expand (RFC 5869 2.3): `len` bytes (at most 255 x 32) from a pseudorandom key and `info`.
pub fn hkdf_expand(prk: &[u8], info: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len + 32); // room for the last block: never moved
    let mut t: Vec<u8> = Vec::new();
    let mut i = 1u8;
    while out.len() < len && i != 0 {
        let mut m = t.clone();
        m.extend_from_slice(info);
        m.push(i);
        crate::zeroize(&mut t);
        t = hmac_sha256(prk, &m).to_vec();
        crate::zeroize(&mut m);
        out.extend_from_slice(&t);
        i = i.wrapping_add(1);
    }
    crate::zeroize(&mut t);
    let cut = len.min(out.len());
    crate::zeroize(&mut out[cut..]);
    out.truncate(len);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hex;

    #[test]
    fn hmac_rfc4231() {
        // test case 2
        assert_eq!(hex(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
        // test case 1
        assert_eq!(hex(&hmac_sha256(&[0x0b; 20], b"Hi There")), "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7");
        // test case 6: a key longer than the block is hashed first
        assert_eq!(hex(&hmac_sha256(&[0xaa; 131], b"Test Using Larger Than Block-Size Key - Hash Key First")), "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54");
    }

    #[test]
    fn hmac_sha384_rfc4231() {
        // test cases 2 and 1 (the same values OpenSSL 3.5 gives)
        assert_eq!(hex(&hmac(Hash::Sha384, b"Jefe", b"what do ya want for nothing?")), "af45d2e376484031617f78d2b58a6b1b9c7ef464f5a01b47e42ec3736322445e8e2240ca5e69e2c78b3239ecfab21649");
        assert_eq!(hex(&hmac(Hash::Sha384, &[0x0b; 20], b"Hi There")), "afd03944d84895626b0825f4ab46907f15f9dadbe4101ec682aa034c7cebc59cfaea9ea9076ede7f4af152e8b2fa9cb6");
        // test case 6: a key longer than SHA-384's 128-byte block
        assert_eq!(hex(&hmac(Hash::Sha384, &[0xaa; 131], b"Test Using Larger Than Block-Size Key - Hash Key First")), "4ece084485813e9088d2c63a041bc5b44f9ef1012a2b588f3cd11f05033ac4c60c2ef6ab4030fe8296248df163f44952");
        // the general one agrees with the SHA-256 one
        assert_eq!(hmac(Hash::Sha256, b"Jefe", b"what do ya want for nothing?"), hmac_sha256(b"Jefe", b"what do ya want for nothing?").to_vec());
        assert_eq!(hkdf_expand_with(Hash::Sha256, &[7; 32], b"info", 50), hkdf_expand(&[7; 32], b"info", 50));
    }

    #[test]
    fn hkdf_rfc5869() {
        // test case 1
        let salt: Vec<u8> = (0..=0x0c).collect();
        let info: Vec<u8> = (0xf0..=0xf9).collect();
        let prk = hkdf_extract(&salt, &[0x0b; 22]);
        assert_eq!(hex(&prk), "077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5");
        assert_eq!(hex(&hkdf_expand(&prk, &info, 42)), "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865");
        // test case 3: no salt, no info
        let prk = hkdf_extract(&[], &[0x0b; 22]);
        assert_eq!(hex(&prk), "19ef24a32c717b167f33a91d6f648bdf96596776afdb6377ac434c1c293ccb04");
        assert_eq!(hex(&hkdf_expand(&prk, &[], 42)), "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8");
    }

    /// PBKDF2: RFC 6070's SHA-1 vectors, and SHA-256 / SHA-512 (a Thai password) as PHP 8.2's
    /// hash_pbkdf2 gives them; HMAC-SHA-512 as PHP's hash_hmac; SHA-1 of FIPS 180's "abc".
    #[test]
    fn pbkdf2_as_rfc_6070_and_php() {
        let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
        assert_eq!(hex(&sha1(b"abc")), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(hex(&pbkdf2(Hash::Sha1, b"password", b"salt", 1, 20).unwrap()), "0c60c80f961f0e71f3a9b524af6012062fe037a6");
        assert_eq!(hex(&pbkdf2(Hash::Sha1, b"password", b"salt", 2, 20).unwrap()), "ea6c014dc72d6f8ccd1ed92ace1d41f0d8de8957");
        assert_eq!(hex(&pbkdf2(Hash::Sha1, b"password", b"salt", 4096, 20).unwrap()), "4b007901b765489abead49d926f721d065a429c1");
        assert_eq!(hex(&pbkdf2(Hash::Sha256, b"password", b"salt", 4096, 32).unwrap()), "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a");
        assert_eq!(
            hex(&pbkdf2(Hash::Sha512, "ไผ่".as_bytes(), b"salt", 1000, 64).unwrap()),
            "b781ae38263e69784c15a499d9d8a047f45585bd69f5372b418a93e316b5317cc124ecd1f6d4b1eab937dc1a1af06d9e24ed74046e5bc2f205a72ebc4f9f645b"
        );
        assert_eq!(
            hex(&hmac(Hash::Sha512, b"key", b"data")),
            "3c5953a18f7303ec653ba170ae334fafa08e3846f2efe317b87efce82376253cb52a8c31ddcde5a3a2eee183c2b34cb91f85e64ddbc325f7692b199473579c58"
        );
        assert_eq!(pbkdf2(Hash::Sha256, b"p", b"s", 0, 32), None);
        assert_eq!(pbkdf2(Hash::Sha256, b"p", b"s", PBKDF2_MAX_ITERATIONS + 1, 32), None, "a file asking for hours");
    }
}
