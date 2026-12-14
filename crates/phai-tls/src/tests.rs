use super::x509::{name_matches, ip_bytes};
use super::client::expand_label;

#[test]
fn names_match_as_rfc_6125_says() {
    assert!(name_matches("example.com", "example.com"));
    assert!(name_matches("*.example.com", "www.example.com"));
    assert!(!name_matches("*.example.com", "example.com"), "a wildcard is one label");
    assert!(!name_matches("*.example.com", "a.b.example.com"), "never two labels");
    assert!(!name_matches("*.com", "example.com"), "never over a one-label suffix");
    assert!(!name_matches("w*.example.com", "www.example.com"), "only the whole leftmost label");
    assert!(!name_matches("", ""));
    assert_eq!(ip_bytes("127.0.0.1"), Some(vec![127, 0, 0, 1]));
    assert_eq!(ip_bytes("[::1]").map(|v| v.len()), Some(16));
    assert_eq!(ip_bytes("example.com"), None);
}

#[test]
fn expand_label_is_built_as_7_1_says() {
    // HkdfLabel for "key", 16 bytes, empty context: 00 10 | 09 "tls13 key" | 00; the output is
    // HKDF-Expand over it, so a different label or length gives a different key
    let s = vec![7u8; 32];
    let a = expand_label(phai_crypto::mac::Hash::Sha256, &s, "key", b"", 16);
    let b = expand_label(phai_crypto::mac::Hash::Sha256, &s, "iv", b"", 16);
    let mut info = vec![0, 16, 9];
    info.extend_from_slice(b"tls13 key");
    info.push(0);
    assert_eq!(a, phai_crypto::mac::hkdf_expand_with(phai_crypto::mac::Hash::Sha256, &s, &info, 16));
    assert_ne!(a, b);
}

// ---- chains made here, signed with P-256, every refusal tried -------------------------------

use super::x509::{check_chain, Cert, ChainError};

fn der(tag: u8, body: &[u8]) -> Vec<u8> {
    let mut v = vec![tag];
    let n = body.len();
    if n < 0x80 {
        v.push(n as u8);
    } else if n < 0x100 {
        v.extend_from_slice(&[0x81, n as u8]);
    } else {
        v.extend_from_slice(&[0x82, (n >> 8) as u8, n as u8]);
    }
    v.extend_from_slice(body);
    v
}

fn seq(parts: &[Vec<u8>]) -> Vec<u8> {
    der(0x30, &parts.concat())
}

fn name(cn: &str) -> Vec<u8> {
    seq(&[der(0x31, &seq(&[der(0x06, &[0x55, 4, 3]), der(0x0c, cn.as_bytes())]))])
}

fn utc(t: &str) -> Vec<u8> {
    der(0x17, t.as_bytes())
}

/// A certificate for `cn` with `key`'s public half, signed by `signer`.
fn cert(cn: &str, issuer: &str, key: &[u8; 32], signer: &[u8; 32], ca: bool, dns: &[&str], from: &str, to: &str) -> Vec<u8> {
    let ecdsa_sha256 = seq(&[der(0x06, &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02])]);
    let public = phai_crypto::p256::public_key(key).unwrap();
    let spki = seq(&[
        seq(&[der(0x06, &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01]), der(0x06, &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07])]),
        der(0x03, &[&[0u8][..], &public[..]].concat()),
    ]);
    let mut exts = vec![seq(&[der(0x06, &[0x55, 0x1d, 0x13]), der(0x04, &seq(&if ca { vec![der(0x01, &[0xff])] } else { vec![] }))])];
    if !dns.is_empty() {
        let names: Vec<Vec<u8>> = dns.iter().map(|d| der(0x82, d.as_bytes())).collect();
        exts.push(seq(&[der(0x06, &[0x55, 0x1d, 0x11]), der(0x04, &seq(&names))]));
    }
    let tbs = seq(&[der(0xa0, &der(0x02, &[2])), der(0x02, &[1]), ecdsa_sha256.clone(), name(issuer), seq(&[utc(from), utc(to)]), name(cn), spki, der(0xa3, &seq(&exts))]);
    let h = phai_crypto::Sha256::digest(&tbs);
    let (r, s) = phai_crypto::p256::sign(signer, &h).unwrap();
    let sig = phai_crypto::p256::der_signature(&r, &s);
    seq(&[tbs, ecdsa_sha256, der(0x03, &[&[0u8][..], &sig[..]].concat())])
}

const NOW: i64 = 1_800_000_000; // 2027-01-15
const FROM: &str = "260101000000Z";
const TO: &str = "280101000000Z";

#[test]
fn a_chain_is_checked_link_by_link() {
    let (root_k, mid_k, leaf_k, other_k) = ([1u8; 32], [2u8; 32], [3u8; 32], [4u8; 32]);
    let root = cert("Phai Root", "Phai Root", &root_k, &root_k, true, &[], FROM, TO);
    let mid = cert("Phai Mid", "Phai Root", &mid_k, &root_k, true, &[], FROM, TO);
    let leaf = cert("shop.example", "Phai Mid", &leaf_k, &mid_k, false, &["shop.example", "*.shop.example"], FROM, TO);
    let roots = vec![Cert::parse(&root).unwrap()];
    // good, in order and out of order, by name and by wildcard
    assert!(check_chain(&[leaf.clone(), mid.clone()], "shop.example", NOW, &roots).is_ok());
    assert!(check_chain(&[leaf.clone(), mid.clone()], "www.shop.example", NOW, &roots).is_ok());
    assert!(check_chain(&[leaf.clone(), root.clone(), mid.clone()], "shop.example", NOW, &roots).is_ok());
    // the wrong name
    assert!(matches!(check_chain(&[leaf.clone(), mid.clone()], "bank.example", NOW, &roots), Err(ChainError::WrongHost(..))));
    assert!(matches!(check_chain(&[leaf.clone(), mid.clone()], "a.b.shop.example", NOW, &roots), Err(ChainError::WrongHost(..))));
    // too early, too late
    assert!(matches!(check_chain(&[leaf.clone(), mid.clone()], "shop.example", 1_700_000_000, &roots), Err(ChainError::NotYet(_))));
    assert!(matches!(check_chain(&[leaf.clone(), mid.clone()], "shop.example", 1_900_000_000, &roots), Err(ChainError::Expired(_))));
    // the middle link missing: its issuer unknown
    assert!(matches!(check_chain(&[leaf.clone()], "shop.example", NOW, &roots), Err(ChainError::UnknownIssuer(n)) if n == "Phai Mid"));
    // no roots, or another root
    assert!(matches!(check_chain(&[leaf.clone(), mid.clone()], "shop.example", NOW, &[]), Err(ChainError::UnknownIssuer(_))));
    // a middle link signed by someone else under the same name: refused
    let fake_mid = cert("Phai Mid", "Phai Root", &mid_k, &other_k, true, &[], FROM, TO);
    assert!(matches!(check_chain(&[leaf.clone(), fake_mid], "shop.example", NOW, &roots), Err(ChainError::BadSignature(_))));
    // one byte of the server's certificate changed: its signature no longer holds
    let mut bent = leaf.clone();
    let at = bent.windows(12).position(|w| w == b"shop.example").unwrap();
    bent[at] = b'S';
    assert!(check_chain(&[bent, mid.clone()], "shop.example", NOW, &roots).is_err());
    // a server certificate used as a CA: refused
    let leaf_as_ca = cert("x.example", "shop.example", &other_k, &leaf_k, false, &["x.example"], FROM, TO);
    assert!(matches!(check_chain(&[leaf_as_ca, leaf.clone(), mid.clone()], "x.example", NOW, &roots), Err(ChainError::NotCa(_))));
    // a self-signed server certificate
    let own = cert("self.example", "self.example", &other_k, &other_k, false, &["self.example"], FROM, TO);
    assert!(matches!(check_chain(&[own], "self.example", NOW, &roots), Err(ChainError::UnknownIssuer(_))));
    // nothing, or garbage
    assert_eq!(check_chain(&[], "shop.example", NOW, &roots).err(), Some(ChainError::Empty));
    assert_eq!(check_chain(&[vec![0x30, 0x03, 1, 2]], "shop.example", NOW, &roots).err(), Some(ChainError::Unreadable(0)));
}

#[test]
fn pem_bundles_are_read() {
    let k = [5u8; 32];
    let c = cert("Root", "Root", &k, &k, true, &[], FROM, TO);
    let b64 = {
        const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut s = String::new();
        for ch in c.chunks(3) {
            let n = (ch[0] as u32) << 16 | (*ch.get(1).unwrap_or(&0) as u32) << 8 | *ch.get(2).unwrap_or(&0) as u32;
            for i in 0..4 {
                s.push(if i <= ch.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
            }
        }
        s
    };
    let lines: Vec<String> = b64.as_bytes().chunks(64).map(|l| String::from_utf8_lossy(l).into_owned()).collect();
    let pem = format!("junk\n-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----\n-----BEGIN CERTIFICATE-----\nnot base64!\n-----END CERTIFICATE-----\n", lines.join("\n"));
    let roots = super::roots::from_pem(pem.as_bytes());
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].name(), "Root");
}

#[test]
fn the_machines_roots_are_found() {
    // every machine Phai runs on has some; Windows' store and the Linux bundles hold over 50
    let n = super::roots::system().len();
    assert!(n > 20, "{n} roots");
}

#[test]
fn the_tls_1_2_prf_gives_the_known_answer() {
    // the P_SHA256 test vector circulated with RFC 5246 (secret, "test label", seed)
    let hx = |s: &str| (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect::<Vec<u8>>();
    let out = super::client::prf(phai_crypto::mac::Hash::Sha256, &hx("9bbe436ba940f017b17652849a71db35"), "test label", &hx("a0ba9f936cda311827a6f796ffd5198c"), 100);
    assert_eq!(out[..16], hx("e3f229ba727be17b8d122620557cd453")[..]);
    assert_eq!(out.len(), 100);
}
