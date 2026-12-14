# Test data

`openssl-signatures.txt`: made on the test VM with OpenSSL 3.5.9 (2026-12-02): a throwaway RSA-2048
key (PKCS#1 v1.5 and PSS, SHA-256), P-256 (SHA-256) and P-384 (SHA-384) keys, all signing the
same message. Only public keys and signatures are kept; the private keys were deleted.

`rsa-php-key.hex`, `rsa-php-sig-sha512.hex` (2026-12-14, phai-phs): a throwaway RSA-2048 key PHP 8.2's openssl made
(PKCS #8 DER, hex) and its PKCS #1 v1.5 SHA-512 signature of the UTF-8 message `ไผ่ phai e-Tax`, for
`rsa::private_tests::signs_as_openssl_signs` (PKCS #1 v1.5 is deterministic: the same bytes are expected).
The key signs nothing else and is kept only here, for the test.
