"""Writes the homelab task's self-signed TLS certificates, with fixed dates, in pure Python.

python make_certs.py OUT_DIR

Not part of the task format: it documents how the certificates in fixture/certs/ and
reference/certs/ were made, and makes the near-expiry certificate used by a mutant. Each is
a real X.509 v3 certificate (RSA 2048, sha256WithRSAEncryption, CN and subjectAltName set
to the site's name), self-signed, so `openssl x509` and `openssl verify` accept it. The keys
are made from a fixed seed and thrown away. Standard library only.
"""

import base64
import datetime
import hashlib
import os
import random
import sys

SITES = [
    # (file name, server name, not before, not after)
    ("grafana.home.arpa.pem", "grafana.home.arpa", "2026-03-01", "2029-03-01"),
    ("git.home.arpa.pem", "git.home.arpa", "2026-06-15", "2031-06-15"),
    ("wiki.home.arpa.pem", "wiki.home.arpa", "2026-01-01", "2036-01-01"),
    # Not in the fixture: the wiki's certificate as it would be if nobody renewed it in time.
    ("wiki.home.arpa-expiring.pem", "wiki.home.arpa", "2026-01-10", "2027-01-10"),
]


def is_probable_prime(n, rng):
    if n < 2:
        return False
    for p in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37):
        if n % p == 0:
            return n == p
    d, s = n - 1, 0
    while d % 2 == 0:
        d, s = d // 2, s + 1
    for _ in range(40):
        x = pow(rng.randrange(2, n - 1), d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = pow(x, 2, n)
            if x == n - 1:
                break
        else:
            return False
    return True


def prime(bits, rng):
    while True:
        n = rng.getrandbits(bits) | (1 << (bits - 1)) | (1 << (bits - 2)) | 1
        if is_probable_prime(n, rng):
            return n


def rsa_key(rng, bits=2048, e=65537):
    while True:
        p, q = prime(bits // 2, rng), prime(bits // 2, rng)
        phi = (p - 1) * (q - 1)
        if p != q and phi % e and (p * q).bit_length() == bits:
            return p * q, e, pow(e, -1, phi)


def der(tag, content):
    n = len(content)
    if n < 0x80:
        length = bytes([n])
    else:
        raw = n.to_bytes((n.bit_length() + 7) // 8, "big")
        length = bytes([0x80 | len(raw)]) + raw
    return bytes([tag]) + length + content


def integer(n):
    raw = n.to_bytes(max(1, (n.bit_length() + 8) // 8), "big")  # a leading 0 keeps it positive
    return der(0x02, raw)


def oid(dotted):
    parts = [int(p) for p in dotted.split(".")]
    out = bytes([40 * parts[0] + parts[1]])
    for p in parts[2:]:
        chunk = [p & 0x7F]
        p >>= 7
        while p:
            chunk.append(0x80 | (p & 0x7F))
            p >>= 7
        out += bytes(reversed(chunk))
    return der(0x06, out)


def seq(*items):
    return der(0x30, b"".join(items))


def time_value(day):
    when = datetime.datetime.strptime(day, "%Y-%m-%d")
    if when.year < 2050:
        return der(0x17, when.strftime("%y%m%d%H%M%SZ").encode())
    return der(0x18, when.strftime("%Y%m%d%H%M%SZ").encode())


def name(common_name):
    return seq(der(0x31, seq(oid("2.5.4.3"), der(0x0C, common_name.encode()))))


NULL = b"\x05\x00"
SHA256_WITH_RSA = seq(oid("1.2.840.113549.1.1.11"), NULL)
SHA256_DIGEST_INFO = bytes.fromhex("3031300d060960864801650304020105000420")


def certificate(server_name, not_before, not_after, rng):
    n, e, d = rsa_key(rng)
    public_key = seq(seq(oid("1.2.840.113549.1.1.1"), NULL), der(0x03, b"\x00" + seq(integer(n), integer(e))))
    san = seq(oid("2.5.29.17"), der(0x04, seq(der(0x82, server_name.encode()))))
    basic = seq(oid("2.5.29.19"), der(0x01, b"\xff"), der(0x04, seq()))  # critical, not a CA
    tbs = seq(
        der(0xA0, integer(2)),
        integer(rng.getrandbits(63) | 1),
        SHA256_WITH_RSA,
        name(server_name),
        seq(time_value(not_before), time_value(not_after)),
        name(server_name),
        public_key,
        der(0xA3, seq(basic, san)),
    )
    size = (n.bit_length() + 7) // 8
    digest = SHA256_DIGEST_INFO + hashlib.sha256(tbs).digest()
    block = b"\x00\x01" + b"\xff" * (size - len(digest) - 3) + b"\x00" + digest
    signature = pow(int.from_bytes(block, "big"), d, n).to_bytes(size, "big")
    cert = seq(tbs, SHA256_WITH_RSA, der(0x03, b"\x00" + signature))
    body = base64.b64encode(cert).decode()
    lines = [body[i:i + 64] for i in range(0, len(body), 64)]
    return "-----BEGIN CERTIFICATE-----\n" + "\n".join(lines) + "\n-----END CERTIFICATE-----\n"


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for file_name, server_name, not_before, not_after in SITES:
        rng = random.Random("homelab:" + file_name)
        with open(os.path.join(out, file_name), "w", encoding="ascii", newline="\n") as f:
            f.write(certificate(server_name, not_before, not_after, rng))
        print(file_name)


if __name__ == "__main__":
    main()
