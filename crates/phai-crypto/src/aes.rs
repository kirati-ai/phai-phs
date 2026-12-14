//! AES (FIPS 197) and GCM (NIST SP 800-38D): TLS_AES_128_GCM_SHA256, the cipher every TLS 1.3
//! server must accept (RFC 8446 9.1). The S-box is built at first use from its definition (the
//! inverse in GF(2^8) and the affine map), not typed in. Tables in memory: not hardened against
//! cache timing on shared machines; ChaCha20-Poly1305 is preferred where that matters.

use std::sync::OnceLock;

/// a b in GF(2^8), eight steps whatever the bytes, by masks rather than branches (a is the
/// state, a secret: phai-ssh's audit, 2026-12-09).
fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        p ^= a & (b & 1).wrapping_neg();
        let hi = a >> 7;
        a = (a << 1) ^ (0x1b & hi.wrapping_neg());
        b >>= 1;
    }
    p
}

fn sbox() -> &'static [u8; 256] {
    static S: OnceLock<[u8; 256]> = OnceLock::new();
    S.get_or_init(|| {
        let mut s = [0u8; 256];
        for (x, out) in s.iter_mut().enumerate() {
            // the multiplicative inverse (0 for 0): x^254
            let mut inv = 1u8;
            let mut p = x as u8;
            let mut e = 254u32;
            while e > 0 {
                if e & 1 == 1 {
                    inv = gmul(inv, p);
                }
                p = gmul(p, p);
                e >>= 1;
            }
            if x == 0 {
                inv = 0;
            }
            let b = inv;
            *out = b ^ b.rotate_left(1) ^ b.rotate_left(2) ^ b.rotate_left(3) ^ b.rotate_left(4) ^ 0x63;
        }
        s
    })
}

/// An AES key, expanded: 128, 192 or 256 bits. Its round keys are wiped when it is dropped.
pub struct Aes {
    rk: Vec<[u8; 16]>,
}

impl Drop for Aes {
    fn drop(&mut self) {
        crate::zeroize(self.rk.as_flattened_mut());
    }
}

impl Aes {
    /// Panics when the key is not 16, 24 or 32 bytes (FIPS 197 5.2); `try_new` says None instead.
    pub fn new(key: &[u8]) -> Aes {
        Aes::try_new(key).expect("an AES key is 16, 24 or 32 bytes")
    }

    /// The key expanded (FIPS 197 5.2), or None when it is not 16, 24 or 32 bytes.
    pub fn try_new(key: &[u8]) -> Option<Aes> {
        if !matches!(key.len(), 16 | 24 | 32) {
            return None;
        }
        let s = sbox();
        let nk = key.len() / 4;
        let nr = nk + 6;
        // all its room at once: a Vec that grows leaves copies of the key in what it gave back
        // (Fable's review F-23)
        let mut w: Vec<[u8; 4]> = Vec::with_capacity(4 * (nr + 1));
        w.extend(key.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]));
        let mut rcon = 1u8;
        for i in nk..4 * (nr + 1) {
            let mut t = w[i - 1];
            if i % nk == 0 {
                t = [s[t[1] as usize] ^ rcon, s[t[2] as usize], s[t[3] as usize], s[t[0] as usize]];
                rcon = gmul(rcon, 2);
            } else if nk > 6 && i % nk == 4 {
                t = t.map(|b| s[b as usize]);
            }
            let p = w[i - nk];
            w.push([p[0] ^ t[0], p[1] ^ t[1], p[2] ^ t[2], p[3] ^ t[3]]);
        }
        let rk = w.chunks(4).map(|c| core::array::from_fn(|i| c[i / 4][i % 4])).collect();
        crate::zeroize(w.as_flattened_mut());
        Some(Aes { rk })
    }

    /// One block encrypted (FIPS 197 5.1).
    pub fn encrypt(&self, block: &[u8; 16]) -> [u8; 16] {
        let s = sbox();
        let nr = self.rk.len() - 1;
        let mut st: [u8; 16] = core::array::from_fn(|i| block[i] ^ self.rk[0][i]);
        for round in 1..=nr {
            // SubBytes and ShiftRows (column-major state: byte r + 4c)
            let mut t = [0u8; 16];
            for c in 0..4 {
                for r in 0..4 {
                    t[r + 4 * c] = s[st[r + 4 * ((c + r) % 4)] as usize];
                }
            }
            if round != nr {
                for c in 0..4 {
                    let a = [t[4 * c], t[4 * c + 1], t[4 * c + 2], t[4 * c + 3]];
                    t[4 * c] = gmul(a[0], 2) ^ gmul(a[1], 3) ^ a[2] ^ a[3];
                    t[4 * c + 1] = a[0] ^ gmul(a[1], 2) ^ gmul(a[2], 3) ^ a[3];
                    t[4 * c + 2] = a[0] ^ a[1] ^ gmul(a[2], 2) ^ gmul(a[3], 3);
                    t[4 * c + 3] = gmul(a[0], 3) ^ a[1] ^ a[2] ^ gmul(a[3], 2);
                }
            }
            st = core::array::from_fn(|i| t[i] ^ self.rk[round][i]);
        }
        st
    }

    /// One block decrypted (FIPS 197 5.3, the inverse cipher): what PKCS #12's AES-CBC needs.
    pub fn decrypt(&self, block: &[u8; 16]) -> [u8; 16] {
        let inv = inv_sbox();
        let nr = self.rk.len() - 1;
        let mut st: [u8; 16] = core::array::from_fn(|i| block[i] ^ self.rk[nr][i]);
        for round in (0..nr).rev() {
            // InvShiftRows and InvSubBytes (byte r + 4c came from column c - r)
            let mut t = [0u8; 16];
            for c in 0..4 {
                for r in 0..4 {
                    t[r + 4 * ((c + r) % 4)] = inv[st[r + 4 * c] as usize];
                }
            }
            for (i, b) in t.iter_mut().enumerate() {
                *b ^= self.rk[round][i];
            }
            if round != 0 {
                for c in 0..4 {
                    let a = [t[4 * c], t[4 * c + 1], t[4 * c + 2], t[4 * c + 3]];
                    t[4 * c] = gmul(a[0], 14) ^ gmul(a[1], 11) ^ gmul(a[2], 13) ^ gmul(a[3], 9);
                    t[4 * c + 1] = gmul(a[0], 9) ^ gmul(a[1], 14) ^ gmul(a[2], 11) ^ gmul(a[3], 13);
                    t[4 * c + 2] = gmul(a[0], 13) ^ gmul(a[1], 9) ^ gmul(a[2], 14) ^ gmul(a[3], 11);
                    t[4 * c + 3] = gmul(a[0], 11) ^ gmul(a[1], 13) ^ gmul(a[2], 9) ^ gmul(a[3], 14);
                }
            }
            st = t;
        }
        st
    }
}

/// The S-box's inverse, from the S-box.
fn inv_sbox() -> &'static [u8; 256] {
    static INV: OnceLock<[u8; 256]> = OnceLock::new();
    INV.get_or_init(|| {
        let s = sbox();
        let mut inv = [0u8; 256];
        for (i, &b) in s.iter().enumerate() {
            inv[b as usize] = i as u8;
        }
        inv
    })
}

/// AES-CBC decryption (SP 800-38A 6.2) and the PKCS #7 padding taken off (RFC 5652 6.3), as
/// PKCS #5's PBES2 encrypts: None when the key is not AES's, the length not whole blocks or the
/// padding wrong (a wrong password, mostly).
pub fn cbc_decrypt(key: &[u8], iv: &[u8; 16], data: &[u8]) -> Option<Vec<u8>> {
    let aes = Aes::try_new(key)?;
    if data.is_empty() || data.len() % 16 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(data.len());
    let mut prev = *iv;
    for c in data.chunks(16) {
        let block: [u8; 16] = c.try_into().ok()?;
        let p = aes.decrypt(&block);
        out.extend((0..16).map(|i| p[i] ^ prev[i]));
        prev = block;
    }
    let pad = *out.last()? as usize;
    if pad == 0 || pad > 16 || !out[out.len() - pad..].iter().all(|&b| b as usize == pad) {
        crate::zeroize(&mut out);
        return None;
    }
    out.truncate(out.len() - pad);
    Some(out)
}

/// Multiplication in GF(2^128) as GCM defines it (SP 800-38D 6.3, bits reflected).
fn gf_mul(x: u128, y: u128) -> u128 {
    let mut z = 0u128;
    let mut v = y;
    // masks, not branches: x and v carry H, GHASH's secret key (phai-ssh's audit, 2026-12-09)
    for i in 0..128 {
        z ^= v & ((x >> (127 - i)) & 1).wrapping_neg();
        let lsb = v & 1;
        v = (v >> 1) ^ ((0xe1u128 << 120) & lsb.wrapping_neg());
    }
    z
}

fn ghash(h: u128, aad: &[u8], ct: &[u8]) -> u128 {
    let mut y = 0u128;
    for part in [aad, ct] {
        for chunk in part.chunks(16) {
            let mut b = [0u8; 16];
            b[..chunk.len()].copy_from_slice(chunk);
            y = gf_mul(y ^ u128::from_be_bytes(b), h);
        }
    }
    let lens = ((aad.len() as u128 * 8) << 64) | (ct.len() as u128 * 8);
    gf_mul(y ^ lens, h)
}

fn ctr(aes: &Aes, j0: [u8; 16], data: &mut [u8]) {
    let mut ctrv = u32::from_be_bytes([j0[12], j0[13], j0[14], j0[15]]);
    for chunk in data.chunks_mut(16) {
        ctrv = ctrv.wrapping_add(1);
        let mut cb = j0;
        cb[12..].copy_from_slice(&ctrv.to_be_bytes());
        let ks = aes.encrypt(&cb);
        for (b, k) in chunk.iter_mut().zip(ks) {
            *b ^= k;
        }
    }
}

fn tag(aes: &Aes, j0: [u8; 16], aad: &[u8], ct: &[u8]) -> [u8; 16] {
    let h = u128::from_be_bytes(aes.encrypt(&[0; 16]));
    let s = ghash(h, aad, ct);
    (u128::from_be_bytes(aes.encrypt(&j0)) ^ s).to_be_bytes()
}

fn j0(nonce: &[u8; 12]) -> [u8; 16] {
    let mut j = [0u8; 16];
    j[..12].copy_from_slice(nonce);
    j[15] = 1;
    j
}

/// GCM's limits (SP 800-38D 5.2.1.1): plaintext at most 2^39 - 256 bits, so the 32-bit counter
/// never comes back round to J0, whose block masks the tag; associated data below 2^64 bits.
const GCM_MAX_PLAIN: u64 = (1 << 36) - 32;
const GCM_MAX_AAD: u64 = (1 << 61) - 1;

fn gcm_lengths_ok(plain: usize, aad: usize) -> bool {
    plain as u64 <= GCM_MAX_PLAIN && aad as u64 <= GCM_MAX_AAD
}

/// AES-GCM sealing with a 96-bit nonce: ciphertext then the 16-byte tag. Panics on a wrong key
/// size or past GCM's length limits.
pub fn gcm_seal(key: &[u8], nonce: &[u8; 12], aad: &[u8], plain: &[u8]) -> Vec<u8> {
    assert!(gcm_lengths_ok(plain.len(), aad.len()), "past GCM's length limits");
    let aes = Aes::new(key);
    let j = j0(nonce);
    let mut out = plain.to_vec();
    ctr(&aes, j, &mut out);
    let t = tag(&aes, j, aad, &out);
    out.extend_from_slice(&t);
    out
}

/// Opening: the plaintext, or None when the tag is wrong (or the key size or lengths cannot be).
pub fn gcm_open(key: &[u8], nonce: &[u8; 12], aad: &[u8], sealed: &[u8]) -> Option<Vec<u8>> {
    if sealed.len() < 16 || !gcm_lengths_ok(sealed.len() - 16, aad.len()) {
        return None;
    }
    let aes = Aes::try_new(key)?;
    let j = j0(nonce);
    let (ct, t) = sealed.split_at(sealed.len() - 16);
    let want = tag(&aes, j, aad, ct);
    if want.iter().zip(t).fold(0u8, |a, (x, y)| a | (x ^ y)) != 0 {
        return None;
    }
    let mut out = ct.to_vec();
    ctr(&aes, j, &mut out);
    Some(out)
}

/// AES-CCM (NIST SP 800-38C; RFC 3610): a nonce of 7 to 13 bytes, a tag of 4 to 16 (even);
/// SMB 3 uses 11 and 16. Sealing gives the ciphertext then the tag.
pub fn ccm_seal(key: &[u8], nonce: &[u8], aad: &[u8], plain: &[u8], tag_len: usize) -> Vec<u8> {
    assert!((7..=13).contains(&nonce.len()) && (4..=16).contains(&tag_len) && tag_len % 2 == 0);
    let aes = Aes::new(key);
    let t = ccm_mac(&aes, nonce, aad, plain, tag_len);
    let mut out = plain.to_vec();
    ccm_ctr(&aes, nonce, &mut out);
    let s0 = aes.encrypt(&ccm_block(nonce, 0));
    out.extend((0..tag_len).map(|i| t[i] ^ s0[i]));
    out
}

/// Opening CCM: the plaintext, or None when the tag is wrong (or the sizes cannot be).
pub fn ccm_open(key: &[u8], nonce: &[u8], aad: &[u8], sealed: &[u8], tag_len: usize) -> Option<Vec<u8>> {
    if !(7..=13).contains(&nonce.len()) || !(4..=16).contains(&tag_len) || tag_len % 2 != 0 || sealed.len() < tag_len {
        return None;
    }
    let aes = Aes::try_new(key)?;
    let (ct, t) = sealed.split_at(sealed.len() - tag_len);
    let mut out = ct.to_vec();
    ccm_ctr(&aes, nonce, &mut out);
    let want = ccm_mac(&aes, nonce, aad, &out, tag_len);
    let s0 = aes.encrypt(&ccm_block(nonce, 0));
    if (0..tag_len).fold(0u8, |a, i| a | (want[i] ^ s0[i] ^ t[i])) != 0 {
        return None;
    }
    Some(out)
}

/// The counter block A_i (SP 800-38C A.3): the size of the length field less one, the nonce, i.
fn ccm_block(nonce: &[u8], i: u64) -> [u8; 16] {
    let q = 15 - nonce.len();
    let mut a = [0u8; 16];
    a[0] = (q - 1) as u8;
    a[1..1 + nonce.len()].copy_from_slice(nonce);
    let be = i.to_be_bytes();
    a[16 - q.min(8)..].copy_from_slice(&be[8 - q.min(8)..]);
    a
}

fn ccm_ctr(aes: &Aes, nonce: &[u8], data: &mut [u8]) {
    for (i, chunk) in data.chunks_mut(16).enumerate() {
        let ks = aes.encrypt(&ccm_block(nonce, i as u64 + 1));
        for (b, k) in chunk.iter_mut().zip(ks) {
            *b ^= k;
        }
    }
}

/// CBC-MAC over B0, the associated data with its length, and the payload (SP 800-38C A.2).
fn ccm_mac(aes: &Aes, nonce: &[u8], aad: &[u8], plain: &[u8], tag_len: usize) -> [u8; 16] {
    let q = 15 - nonce.len();
    let mut b0 = [0u8; 16];
    b0[0] = (u8::from(!aad.is_empty()) << 6) | ((((tag_len - 2) / 2) as u8) << 3) | (q - 1) as u8;
    b0[1..1 + nonce.len()].copy_from_slice(nonce);
    let n = (plain.len() as u64).to_be_bytes();
    b0[16 - q.min(8)..].copy_from_slice(&n[8 - q.min(8)..]);
    let mut x = aes.encrypt(&b0);
    let absorb = |x: &mut [u8; 16], data: &[u8]| {
        for chunk in data.chunks(16) {
            for (a, b) in x.iter_mut().zip(chunk) {
                *a ^= b;
            }
            *x = aes.encrypt(x);
        }
    };
    if !aad.is_empty() {
        let mut a = if aad.len() < 0xff00 {
            (aad.len() as u16).to_be_bytes().to_vec()
        } else if (aad.len() as u64) < 1 << 32 {
            [&[0xff, 0xfe][..], &(aad.len() as u32).to_be_bytes()].concat()
        } else {
            [&[0xff, 0xff][..], &(aad.len() as u64).to_be_bytes()].concat()
        };
        a.extend_from_slice(aad);
        a.resize(a.len().div_ceil(16) * 16, 0);
        absorb(&mut x, &a);
    }
    // the payload, its last block padded with zeros
    let whole = plain.len() / 16 * 16;
    absorb(&mut x, &plain[..whole]);
    if whole < plain.len() {
        let mut last = [0u8; 16];
        last[..plain.len() - whole].copy_from_slice(&plain[whole..]);
        absorb(&mut x, &last);
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hex;

    #[test]
    fn the_sbox_from_its_definition() {
        let s = sbox();
        assert_eq!((s[0x00], s[0x01], s[0x53], s[0xff]), (0x63, 0x7c, 0xed, 0x16));
    }

    #[test]
    fn fips197_examples() {
        // Appendix C.1 and C.3
        let pt: [u8; 16] = core::array::from_fn(|i| (i as u8) * 0x11);
        let k128: Vec<u8> = (0..16).collect();
        assert_eq!(hex(&Aes::new(&k128).encrypt(&pt)), "69c4e0d86a7b0430d8cdb78070b4c55a");
        let k256: Vec<u8> = (0..32).collect();
        assert_eq!(hex(&Aes::new(&k256).encrypt(&pt)), "8ea2b7ca516745bfeafc49904b496089");
    }

    #[test]
    fn gcm_spec_test_cases() {
        // the GCM specification's test cases 1 and 2 (zero key, zero nonce)
        assert_eq!(hex(&gcm_seal(&[0; 16], &[0; 12], &[], &[])), "58e2fccefa7e3061367f1d57a4e7455a");
        assert_eq!(hex(&gcm_seal(&[0; 16], &[0; 12], &[], &[0; 16])), "0388dace60b6a392f328c2b971b2fe78ab6e47d42cec13bdf53a67b21257bddf");
        let s = gcm_seal(&[3; 16], &[9; 12], b"aad", "ใบไผ่".as_bytes());
        assert_eq!(gcm_open(&[3; 16], &[9; 12], b"aad", &s).as_deref(), Some("ใบไผ่".as_bytes()));
        let mut bad = s.clone();
        bad[0] ^= 1;
        assert_eq!(gcm_open(&[3; 16], &[9; 12], b"aad", &bad), None);
    }

    #[test]
    fn ccm_sp800_38c_and_rfc3610() {
        let unhex = |t: &str| (0..t.len()).step_by(2).map(|i| u8::from_str_radix(&t[i..i + 2], 16).unwrap()).collect::<Vec<u8>>();
        let k = unhex("404142434445464748494a4b4c4d4e4f");
        let p = |a: u8, b: u8| (a..=b).collect::<Vec<u8>>();
        // SP 800-38C appendix C, examples 1 to 3
        assert_eq!(hex(&ccm_seal(&k, &p(0x10, 0x16), &p(0, 7), &p(0x20, 0x23), 4)), "7162015b4dac255d");
        assert_eq!(hex(&ccm_seal(&k, &p(0x10, 0x17), &p(0, 15), &p(0x20, 0x2f), 6)), "d2a1f0e051ea5f62081a7792073d593d1fc64fbfaccd");
        assert_eq!(hex(&ccm_seal(&k, &p(0x10, 0x1b), &p(0, 19), &p(0x20, 0x37), 8)), "e3b201a9f5b71a7a9b1ceaeccd97e70b6176aad9a4428aa5484392fbc1b09951");
        // RFC 3610 packet vector 1: a 13-byte nonce, 8 bytes in the clear before, an 8-byte tag
        let k3 = p(0xc0, 0xcf);
        let n3 = unhex("00000003020100a0a1a2a3a4a5");
        let sealed = ccm_seal(&k3, &n3, &p(0, 7), &p(8, 0x1e), 8);
        assert_eq!(hex(&sealed), "588c979a61c663d2f066d0c2c0f989806d5f6b61dac38417e8d12cfdf926e0");
        assert_eq!(ccm_open(&k3, &n3, &p(0, 7), &sealed, 8), Some(p(8, 0x1e)));
        // SMB 3's sizes, both ways; one bit changed anywhere: refused
        let s = ccm_seal(&[7; 16], &[1; 11], &[2; 32], "ปล้องไผ่".as_bytes(), 16);
        assert_eq!(ccm_open(&[7; 16], &[1; 11], &[2; 32], &s, 16).as_deref(), Some("ปล้องไผ่".as_bytes()));
        for at in [0, s.len() - 1] {
            let mut bad = s.clone();
            bad[at] ^= 1;
            assert_eq!(ccm_open(&[7; 16], &[1; 11], &[2; 32], &bad, 16), None);
        }
        assert_eq!(ccm_open(&[7; 16], &[1; 11], &[3; 32], &s, 16), None, "the associated data is checked");
        assert_eq!(ccm_open(&[7; 16], &[1; 11], &[2; 32], &s[..5], 16), None);
        // AES-256 and an empty message
        let e = ccm_seal(&[9; 32], &[4; 11], &[], &[], 16);
        assert_eq!(ccm_open(&[9; 32], &[4; 11], &[], &e, 16), Some(vec![]));
    }

    #[test]
    fn wrong_key_sizes_are_refused() {
        for n in [0, 1, 15, 17, 20, 31, 33, 64] {
            assert!(Aes::try_new(&vec![7; n]).is_none(), "{n} bytes");
            assert_eq!(gcm_open(&vec![7; n], &[0; 12], &[], &[0; 32]), None);
            assert_eq!(ccm_open(&vec![7; n], &[1; 11], &[], &[0; 32], 16), None);
        }
        assert!(std::panic::catch_unwind(|| Aes::new(&[0; 20])).is_err());
        // AES-192 (FIPS 197 C.2)
        let k: Vec<u8> = (0..24).collect();
        let pt: [u8; 16] = core::array::from_fn(|i| (i as u8) * 0x11);
        assert_eq!(hex(&Aes::try_new(&k).unwrap().encrypt(&pt)), "dda97ca4864cdfe06eaf70a0ec0d7191");
    }

    #[test]
    fn gcm_length_limits() {
        assert!(gcm_lengths_ok((1 << 36) - 32, 0));
        assert!(!gcm_lengths_ok((1 << 36) - 31, 0), "one byte more and the counter reaches J0");
        assert!(!gcm_lengths_ok(0, 1 << 61));
    }

    /// FIPS 197 C.1 and C.3 back again; AES-256-CBC of SP 800-38A F.2.6 and of PHP 8.2's openssl
    /// (`openssl_encrypt(..., 'aes-256-cbc')`, PKCS #7 padded) decrypted; a wrong key: None.
    #[test]
    fn decrypts_as_fips_197_and_openssl() {
        let h = |s: &str| -> Vec<u8> { (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect() };
        let pt: [u8; 16] = h("00112233445566778899aabbccddeeff").try_into().unwrap();
        for (key, ct) in [("000102030405060708090a0b0c0d0e0f", "69c4e0d86a7b0430d8cdb78070b4c55a"), ("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f", "8ea2b7ca516745bfeafc49904b496089")] {
            let a = Aes::new(&h(key));
            let ct: [u8; 16] = h(ct).try_into().unwrap();
            assert_eq!(a.encrypt(&pt), ct);
            assert_eq!(a.decrypt(&ct), pt);
        }
        let key = h("603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4");
        let iv: [u8; 16] = h("000102030405060708090a0b0c0d0e0f").try_into().unwrap();
        let a = Aes::new(&key);
        let x: Vec<u8> = h("6bc1bee22e409f96e93d7e117393172a").iter().zip(iv.iter()).map(|(p, v)| p ^ v).collect();
        assert_eq!(a.encrypt(&x.try_into().unwrap()).to_vec(), h("f58c4c04d6e5f1ba779eabfb5f7bfbd6"));
        let php = h("89c29489531fce41fc3f526588d75cb05afd481ad5160b43b956637d73235744b528641ddd61ce983c0eaaea02d8fbbe80ef3cae94c05da7ed2b14d8c5fd9ba7");
        assert_eq!(cbc_decrypt(&key, &iv, &php).unwrap(), "ไผ่ PKCS#12 test, more than one block long.".as_bytes());
        let mut wrong = key.clone();
        wrong[0] ^= 1;
        assert_eq!(cbc_decrypt(&wrong, &iv, &php), None, "a wrong key's padding is wrong");
        assert_eq!(cbc_decrypt(&key, &iv, &php[..20]), None, "not whole blocks");
    }
}
