//! The checksums that rip logs use.

use std::collections::VecDeque;

use fi_model::{ArSum, TrackSums};

/// The CRC-32 of ZIP files, reversed.
const POLYNOMIAL: u32 = 0xedb8_8320;

/// `TABLES[n][b]` is the CRC of the byte `b` followed by `n` zeros.
const TABLES: [[u32; 256]; 4] = tables();

#[allow(clippy::indexing_slicing)] // Worked out by the compiler.
const fn tables() -> [[u32; 256]; 4] {
    let mut tables = [[0; 256]; 4];
    let mut byte = 0;
    while byte < 256 {
        let mut crc = byte as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = (crc >> 1) ^ if crc & 1 == 1 { POLYNOMIAL } else { 0 };
            bit += 1;
        }
        tables[0][byte] = crc;
        byte += 1;
    }
    let mut n = 1;
    while n < 4 {
        let mut byte = 0;
        while byte < 256 {
            let before = tables[n - 1][byte];
            tables[n][byte] = (before >> 8) ^ tables[0][(before & 0xff) as usize];
            byte += 1;
        }
        n += 1;
    }
    tables
}

fn table(n: usize, byte: u32) -> u32 {
    let row = TABLES
        .get(n)
        .and_then(|row| row.get((byte & 0xff) as usize));
    row.copied().unwrap_or_default()
}

/// CRC-32, a block at a time.
#[derive(Debug, Clone)]
pub struct Crc32 {
    state: u32,
    len: u64,
}

impl Default for Crc32 {
    fn default() -> Self {
        Self { state: !0, len: 0 }
    }
}

impl Crc32 {
    pub fn update(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<4>();
        for word in words {
            self.word(u32::from_le_bytes(*word));
        }
        for byte in rest {
            self.state = (self.state >> 8) ^ table(0, self.state ^ u32::from(*byte));
        }
        self.len += rest.len() as u64;
    }

    /// Four bytes, the lowest first.
    fn word(&mut self, word: u32) {
        let mixed = self.state ^ word;
        self.state =
            table(3, mixed) ^ table(2, mixed >> 8) ^ table(1, mixed >> 16) ^ table(0, mixed >> 24);
        self.len += 4;
    }

    pub fn value(&self) -> u32 {
        !self.state
    }

    /// How many bytes went in.
    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// The CRC-32 of two blocks together, from that of each and the length of the
/// second in bytes.
pub fn crc32_combine(a: u32, b: u32, len_b: u64) -> u32 {
    // Zeros after `a` multiply it by a power of x, found by squaring.
    let mut power = 1 << 23; // x^8, one byte.
    let mut result = a;
    let mut len = len_b;
    while len > 0 {
        if len & 1 == 1 {
            result = multiply(result, power);
        }
        power = multiply(power, power);
        len >>= 1;
    }
    result ^ b
}

/// The CRC-32 of as many zeros.
pub fn crc32_of_zeros(len: u64) -> u32 {
    !crc32_combine(!0, 0, len)
}

/// Multiplies two polynomials modulo that of the CRC. The highest bit is x^0.
fn multiply(a: u32, mut b: u32) -> u32 {
    let mut product = 0;
    for bit in (0..32).rev() {
        if a >> bit & 1 == 1 {
            product ^= b;
        }
        b = (b >> 1) ^ if b & 1 == 1 { POLYNOMIAL } else { 0 };
    }
    product
}

/// Five sectors of a CD, which AccurateRip leaves out at the ends of a disc.
const LEFT_OUT: usize = 5 * 588;

/// Works out every sum of a track of CD audio, frame by frame.
#[derive(Debug, Clone, Default)]
pub struct RipSums {
    crc: Crc32,
    without_nulls: Crc32,
    all: ArSum,
    /// What the first frames add.
    head: ArSum,
    /// The last frames, whose part is known only at the end.
    ring: VecDeque<u32>,
}

impl RipSums {
    pub fn add(&mut self, frame: [i16; 2]) {
        let [left, right] = frame.map(|sample| u32::from(sample as u16));
        let value = left | right << 16;
        let position = self.crc.len() / 4 + 1;
        self.crc.word(value);
        if left != 0 && right != 0 {
            self.without_nulls.word(value);
        } else if value != 0 {
            let sample = (left | right) as u16;
            self.without_nulls.update(&sample.to_le_bytes());
        }
        let product = product(value, position);
        self.all = plus(self.all, product);
        if position < LEFT_OUT as u64 {
            self.head = plus(self.head, product);
        }
        if self.ring.len() == LEFT_OUT {
            self.ring.pop_front();
        }
        self.ring.push_back(value);
    }

    pub fn finish(self) -> TrackSums {
        let frames = self.crc.len() / 4;
        let first = frames - self.ring.len() as u64 + 1;
        let (mut tail, mut both) = (ArSum::default(), ArSum::default());
        for (position, value) in (first..).zip(&self.ring) {
            let product = product(*value, position);
            tail = plus(tail, product);
            if position < LEFT_OUT as u64 {
                both = plus(both, product);
            }
        }
        TrackSums {
            frames,
            crc: self.crc.value(),
            crc_without_nulls: self.without_nulls.value(),
            bytes_without_nulls: self.without_nulls.len(),
            middle: self.all,
            first: minus(self.all, self.head),
            last: minus(self.all, tail),
            only: plus(minus(minus(self.all, self.head), tail), both),
        }
    }
}

fn product(value: u32, position: u64) -> ArSum {
    let product = u64::from(value) * position;
    let low = product as u32;
    ArSum {
        v1: low,
        v2: low.wrapping_add((product >> 32) as u32),
    }
}

fn plus(a: ArSum, b: ArSum) -> ArSum {
    ArSum {
        v1: a.v1.wrapping_add(b.v1),
        v2: a.v2.wrapping_add(b.v2),
    }
}

fn minus(a: ArSum, b: ArSum) -> ArSum {
    ArSum {
        v1: a.v1.wrapping_sub(b.v1),
        v2: a.v2.wrapping_sub(b.v2),
    }
}
