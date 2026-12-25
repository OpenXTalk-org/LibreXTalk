//! Message digests: MD5, SHA-1, SHA-2, and SHA-3, for `md5Digest`,
//! `sha1Digest`, and `messageDigest` (DIG-1). Written from their published
//! descriptions, RFC 1321, FIPS 180-4, and FIPS 202.
//!
//! All but SHA-3 work alike: the message is padded to whole blocks with its
//! length at the end, and each block is mixed into a small state, which is
//! the digest.

use std::sync::OnceLock;

/// The message, a 1 bit, zeros, and its length in bits, to whole blocks.
/// `size` is the width of the length: 8 bytes, or 16 for the long SHA-2s.
fn padded(message: &[u8], block: usize, size: usize, big: bool) -> Vec<u8> {
    let mut data = message.to_vec();
    data.push(0x80);
    while data.len() % block != block - size {
        data.push(0);
    }
    let bits = (message.len() as u128) * 8;
    if big {
        data.extend(&bits.to_be_bytes()[16 - size..]);
    } else {
        data.extend(&bits.to_le_bytes()[..size]);
    }
    data
}

pub fn md5(message: &[u8]) -> Vec<u8> {
    const TURN: [[u32; 4]; 4] = [
        [7, 12, 17, 22],
        [5, 9, 14, 20],
        [4, 11, 16, 23],
        [6, 10, 15, 21],
    ];
    // The constants are the first 32 bits of the sines of 1 to 64.
    let sine = |i: usize| ((i as f64 + 1.0).sin().abs() * 4_294_967_296.0) as u32;
    let mut state = [0x6745_2301u32, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    for block in padded(message, 64, 8, false).chunks(64) {
        let word = |i: usize| {
            u32::from_le_bytes([
                block[4 * i],
                block[4 * i + 1],
                block[4 * i + 2],
                block[4 * i + 3],
            ])
        };
        let [mut a, mut b, mut c, mut d] = state;
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let sum = f
                .wrapping_add(a)
                .wrapping_add(sine(i))
                .wrapping_add(word(g));
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(sum.rotate_left(TURN[i / 16][i % 4]));
        }
        for (s, v) in state.iter_mut().zip([a, b, c, d]) {
            *s = s.wrapping_add(v);
        }
    }
    state.iter().flat_map(|s| s.to_le_bytes()).collect()
}

pub fn sha1(message: &[u8]) -> Vec<u8> {
    let mut state = [
        0x6745_2301u32,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    for block in padded(message, 64, 8, true).chunks(64) {
        let mut w: Vec<u32> = words32(block);
        for i in 16..80 {
            w.push((w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1));
        }
        let [mut a, mut b, mut c, mut d, mut e] = state;
        for (i, word) in w.iter().enumerate() {
            let (f, k) = match i / 20 {
                0 => ((b & c) | (!b & d), 0x5a82_7999u32),
                1 => (b ^ c ^ d, 0x6ed9_eba1),
                2 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let next = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*word);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, next);
        }
        for (s, v) in state.iter_mut().zip([a, b, c, d, e]) {
            *s = s.wrapping_add(v);
        }
    }
    state.iter().flat_map(|s| s.to_be_bytes()).collect()
}

fn words32(block: &[u8]) -> Vec<u32> {
    block
        .chunks(4)
        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
        .collect()
}

/// The first prime numbers, which the SHA-2 constants are made from.
fn primes(count: usize) -> Vec<u128> {
    let mut found: Vec<u128> = Vec::new();
    let mut n = 2;
    while found.len() < count {
        if found.iter().all(|p| n % p != 0) {
            found.push(n);
        }
        n += 1;
    }
    found
}

/// The first 64 bits after the point of a prime's square root (`power` 2) or
/// cube root (3), found bit by bit in whole numbers, so every digit is right.
fn root_bits(prime: u128, power: u32) -> u64 {
    // The root scaled by 2^64 is the largest r whose power is at most the
    // prime scaled by 2^(64 * power): too big for 128 bits, so compared by
    // parts, in 32-bit pieces.
    let mut root: u128 = 0;
    for bit in (0..72).rev() {
        let tried = root | (1 << bit);
        if power_at_most(tried, power, prime) {
            root = tried;
        }
    }
    root as u64
}

/// Whether `r` to the `power` is at most `prime` times 2^(64 * power).
fn power_at_most(r: u128, power: u32, prime: u128) -> bool {
    let limbs = |n: u128| -> Vec<u64> {
        (0..4)
            .map(|i| (n >> (32 * i)) as u64 & 0xffff_ffff)
            .collect()
    };
    let mut product = limbs(r);
    for _ in 1..power {
        let by = limbs(r);
        let mut next = vec![0u64; product.len() + by.len() + 1];
        for (i, a) in product.iter().enumerate() {
            let mut carry = 0;
            for (j, b) in by.iter().enumerate() {
                let sum = next[i + j] + a * b + carry;
                next[i + j] = sum & 0xffff_ffff;
                carry = sum >> 32;
            }
            next[i + by.len()] += carry;
        }
        product = next;
    }
    let mut limit = vec![0u64; 2 * power as usize];
    limit.extend(limbs(prime));
    let size = product.len().max(limit.len());
    product.resize(size, 0);
    limit.resize(size, 0);
    product.iter().rev().le(limit.iter().rev())
}

/// The first 64 bits of the cube roots of the first 80 primes, which SHA-2
/// mixes in: worked out once.
fn cube_roots() -> &'static [u64] {
    static ROOTS: OnceLock<Vec<u64>> = OnceLock::new();
    ROOTS.get_or_init(|| primes(80).iter().map(|p| root_bits(*p, 3)).collect())
}

fn sha2_short(message: &[u8], start: [u32; 8], length: usize) -> Vec<u8> {
    let k: Vec<u32> = cube_roots().iter().map(|r| (r >> 32) as u32).collect();
    let mut state = start;
    for block in padded(message, 64, 8, true).chunks(64) {
        let mut w = words32(block);
        for i in 16..64 {
            let (x, y) = (w[i - 15], w[i - 2]);
            let s0 = x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3);
            let s1 = y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10);
            w.push(
                w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1),
            );
        }
        let mut v = state;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let choice = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let one = v[7]
                .wrapping_add(s1)
                .wrapping_add(choice)
                .wrapping_add(k[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let most = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(one);
            v[0] = one.wrapping_add(s0).wrapping_add(most);
        }
        for (s, x) in state.iter_mut().zip(v) {
            *s = s.wrapping_add(x);
        }
    }
    let mut out: Vec<u8> = state.iter().flat_map(|s| s.to_be_bytes()).collect();
    out.truncate(length);
    out
}

fn sha2_long(message: &[u8], start: [u64; 8], length: usize) -> Vec<u8> {
    let k = cube_roots();
    let mut state = start;
    for block in padded(message, 128, 16, true).chunks(128) {
        let mut w: Vec<u64> = block
            .chunks(8)
            .map(|b| u64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
            .collect();
        for i in 16..80 {
            let (x, y) = (w[i - 15], w[i - 2]);
            let s0 = x.rotate_right(1) ^ x.rotate_right(8) ^ (x >> 7);
            let s1 = y.rotate_right(19) ^ y.rotate_right(61) ^ (y >> 6);
            w.push(
                w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1),
            );
        }
        let mut v = state;
        for i in 0..80 {
            let s1 = v[4].rotate_right(14) ^ v[4].rotate_right(18) ^ v[4].rotate_right(41);
            let choice = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let one = v[7]
                .wrapping_add(s1)
                .wrapping_add(choice)
                .wrapping_add(k[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(28) ^ v[0].rotate_right(34) ^ v[0].rotate_right(39);
            let most = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(one);
            v[0] = one.wrapping_add(s0).wrapping_add(most);
        }
        for (s, x) in state.iter_mut().zip(v) {
            *s = s.wrapping_add(x);
        }
    }
    let mut out: Vec<u8> = state.iter().flat_map(|s| s.to_be_bytes()).collect();
    out.truncate(length);
    out
}

/// SHA-3 (FIPS 202): the message is mixed into 25 words, a part at a time,
/// and the digest read out of them. `length` is the digest's, in bytes.
fn sha3(message: &[u8], length: usize) -> Vec<u8> {
    let rate = 200 - 2 * length;
    let mut data = message.to_vec();
    data.push(0x06);
    data.resize(data.len().next_multiple_of(rate), 0);
    if let Some(last) = data.last_mut() {
        *last |= 0x80;
    }
    let mut a = [0u64; 25];
    for block in data.chunks(rate) {
        for (word, b) in a.iter_mut().zip(block.chunks(8)) {
            *word ^= u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
        }
        // The bits that make each round different come from a small
        // shift register.
        let mut register = 1u8;
        for _ in 0..24 {
            // Each word with the parity of two columns.
            let column = |x: usize| (0..5).fold(0, |sum, y| sum ^ a[x + 5 * y]);
            let c: [u64; 5] = std::array::from_fn(column);
            for (i, word) in a.iter_mut().enumerate() {
                *word ^= c[(i + 4) % 5] ^ c[(i + 1) % 5].rotate_left(1);
            }
            // Each word turned, and moved to another place.
            let (mut x, mut y, mut carried) = (1, 0, a[1]);
            for t in 0..24u32 {
                (x, y) = (y, (2 * x + 3 * y) % 5);
                let turned = carried.rotate_left((t + 1) * (t + 2) / 2 % 64);
                carried = std::mem::replace(&mut a[x + 5 * y], turned);
            }
            for row in a.chunks_mut(5) {
                let old = [row[0], row[1], row[2], row[3], row[4]];
                for (x, word) in row.iter_mut().enumerate() {
                    *word = old[x] ^ (!old[(x + 1) % 5] & old[(x + 2) % 5]);
                }
            }
            for j in 0..7 {
                if register & 1 == 1 {
                    a[0] ^= 1 << ((1u32 << j) - 1);
                }
                register = (register << 1) ^ if register & 0x80 != 0 { 0x71 } else { 0 };
            }
        }
    }
    let mut out: Vec<u8> = a.iter().flat_map(|w| w.to_le_bytes()).collect();
    out.truncate(length);
    out
}

pub fn sha512(message: &[u8]) -> Vec<u8> {
    digest("sha-512", message).unwrap_or_default()
}

/// A digest by its name, as `messageDigest` takes it; `None` for a kind
/// that isn't built.
pub fn digest(kind: &str, message: &[u8]) -> Option<Vec<u8>> {
    // SHA-256 and SHA-512 start from the square roots of the first eight
    // primes; SHA-384 from those of the ninth to sixteenth, and SHA-224 from
    // the second halves of the same.
    let roots = |skip: usize| -> [u64; 8] {
        let primes = primes(16);
        std::array::from_fn(|i| root_bits(primes[skip + i], 2))
    };
    Some(match kind.to_lowercase().as_str() {
        "md5" => md5(message),
        "sha-1" => sha1(message),
        "sha-224" => sha2_short(message, roots(8).map(|r| r as u32), 28),
        "sha-256" => sha2_short(message, roots(0).map(|r| (r >> 32) as u32), 32),
        "sha-384" => sha2_long(message, roots(8), 48),
        "sha-512" => sha2_long(message, roots(0), 64),
        "sha3-224" => sha3(message, 28),
        "sha3-256" => sha3(message, 32),
        "sha3-384" => sha3(message, 48),
        "sha3-512" => sha3(message, 64),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    #[test]
    fn digests_match_the_published_examples() {
        // DIG-1: "abc", from RFC 1321 and FIPS 180's examples.
        let of = |kind: &str| hex(&digest(kind, b"abc").unwrap());
        assert_eq!(of("MD5"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(of("SHA-1"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            of("SHA-224"),
            "23097d223405d8228642a477bda255b32aadbce4bda0b3f7e36c9da7"
        );
        assert_eq!(
            of("SHA-256"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            of("SHA-384"),
            "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7"
        );
        assert_eq!(
            of("SHA-512"),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
        assert_eq!(
            of("SHA3-224"),
            "e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf"
        );
        assert_eq!(
            of("SHA3-256"),
            "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"
        );
        assert_eq!(
            of("SHA3-384"),
            "ec01498288516fc926459f58e2c6ad8df9b473cb0fc08c2596da7cf0e49be4b298d88cea927ac7f539f1edf228376d25"
        );
        assert_eq!(
            of("SHA3-512"),
            "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0"
        );
        // One that fills more than a block, and nothing at all.
        assert_eq!(hex(&md5(b"")), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(
            hex(&sha1(&[b'a'; 119])),
            "ee971065aaa017e0632a8ca6c77bb3bf8b1dfc56"
        );
        assert_eq!(digest("rot13", b"abc"), None);
    }
}
