# Blowfish's P-array and S-boxes are the hex digits of pi's fraction (Schneier 1993): computed here
# (Machin's formula on Python's integers), not copied.
N = 1042 * 8 + 16  # hex digits wanted, with guard
bits = N * 4 + 64
one = 1 << bits
def arctan_inv(x):
    s = 0; t = one // x; k = 1; x2 = x * x; sign = 1
    while t:
        s += sign * (t // k)
        t //= x2; k += 2; sign = -sign
    return s
pi = 16 * arctan_inv(5) - 4 * arctan_inv(239)
frac = pi - 3 * one
h = (frac * (16 ** N)) >> bits
hx = format(h, 'x').rjust(N, '0')
words = [hx[i*8:(i+1)*8] for i in range(1042)]
print(words[0], words[1], words[17], words[18], words[18+255], words[18+256], words[-1])
import sys
with open(sys.argv[1] if len(sys.argv) > 1 else 'blowfish_consts.rs', 'w') as f:
    f.write("// The hex digits of pi's fraction, 32 bits at a time: Blowfish's P-array (18) and S-boxes (4 x 256),\n// computed by tools/pi-hex.py (Machin's formula), as Blowfish's paper defines them.\n")
    f.write("pub(super) const P: [u32; 18] = [\n")
    for i in range(18):
        f.write(f"    0x{words[i]},\n")
    f.write("];\n\npub(super) const S: [[u32; 256]; 4] = [\n")
    for b in range(4):
        f.write("    [\n")
        ws = words[18 + 256*b: 18 + 256*(b+1)]
        for r in range(0, 256, 8):
            f.write("        " + ", ".join("0x" + w for w in ws[r:r+8]) + ",\n")
        f.write("    ],\n")
    f.write("];\n")
