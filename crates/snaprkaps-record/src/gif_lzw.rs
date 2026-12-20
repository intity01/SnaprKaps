//! Pure safe GIF picture compressor (LZW with codes of up to 12 bits, in blocks of 255 bytes).

use std::io::{self, Write};

const MAX_CODES: u16 = 4096;
const EMPTY: u32 = u32::MAX;
const HASH_LEN: usize = 8192;

/// Tables kept from picture to picture, so that compressing one allocates nothing.
pub struct Lzw {
    /// Known strings: `prefix code << 20 | next pixel << 12 | code of the string`.
    table: Vec<u32>,
    packed: BitPacker,
}

impl Default for Lzw {
    fn default() -> Self {
        Self {
            table: vec![EMPTY; HASH_LEN],
            packed: BitPacker::default(),
        }
    }
}

#[derive(Default)]
struct BitPacker {
    bytes: Vec<u8>,
    acc: u32,
    bits: u32,
}

impl BitPacker {
    fn push(&mut self, code: u16, width: u32) {
        self.acc |= u32::from(code) << self.bits;
        self.bits += width;
        while self.bits >= 8 {
            self.bytes.push(self.acc as u8);
            self.acc >>= 8;
            self.bits -= 8;
        }
    }

    /// Writes everything as GIF data blocks and starts over.
    fn write(&mut self, out: &mut impl Write) -> io::Result<()> {
        if self.bits > 0 {
            self.bytes.push(self.acc as u8);
        }
        for block in self.bytes.chunks(255) {
            out.write_all(&[block.len() as u8])?;
            out.write_all(block)?;
        }
        (self.acc, self.bits) = (0, 0);
        self.bytes.clear();
        out.write_all(&[0])
    }
}

impl Lzw {
    /// Compresses `pixels`, all of them below `1 << bits` (`bits` is 2 to 8).
    pub fn write(&mut self, out: &mut impl Write, pixels: &[u8], bits: u8) -> io::Result<()> {
        out.write_all(&[bits])?;
        let clear = 1u16 << bits;
        let (end, first_free) = (clear + 1, clear + 2);
        let first_width = u32::from(bits) + 1;
        let (mut next_code, mut width) = (first_free, first_width);

        self.table.fill(EMPTY);
        self.packed.push(clear, width);
        let Some((&first, rest)) = pixels.split_first() else {
            self.packed.push(end, width);
            return self.packed.write(out);
        };
        let mut prefix = u16::from(first);
        for &pixel in rest {
            let slot = match find(&self.table, prefix, pixel) {
                Ok(longer) => {
                    prefix = longer;
                    continue;
                }
                Err(slot) => slot,
            };
            self.packed.push(prefix, width);
            if next_code < MAX_CODES {
                self.table[slot] = key(prefix, pixel) << 12 | u32::from(next_code);
                if next_code == 1 << width && width < 12 {
                    width += 1;
                }
                next_code += 1;
            } else {
                // Full. Going on with the full table was tried: no smaller on real screens.
                self.packed.push(clear, width);
                self.table.fill(EMPTY);
                (next_code, width) = (first_free, first_width);
            }
            prefix = u16::from(pixel);
        }
        self.packed.push(prefix, width);
        self.packed.push(end, width);
        self.packed.write(out)
    }
}

fn key(prefix: u16, pixel: u8) -> u32 {
    u32::from(prefix) << 8 | u32::from(pixel)
}

/// The code of `prefix` followed by `pixel`, or the free slot where it belongs.
fn find(table: &[u32], prefix: u16, pixel: u8) -> Result<u16, usize> {
    let key = key(prefix, pixel);
    let mut slot = (key.wrapping_mul(2_654_435_761) >> 19) as usize & (HASH_LEN - 1);
    loop {
        let entry = table[slot];
        if entry == EMPTY {
            return Err(slot);
        }
        if entry >> 12 == key {
            return Ok((entry & 0xFFF) as u16);
        }
        slot = (slot + 1) & (HASH_LEN - 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plain decoder, written from the GIF89a text.
    fn decode(data: &[u8]) -> Vec<u8> {
        let bits = data[0];
        let (mut packed, mut at) = (Vec::new(), 1);
        while data[at] != 0 {
            let len = usize::from(data[at]);
            packed.extend_from_slice(&data[at + 1..at + 1 + len]);
            at += 1 + len;
        }
        assert_eq!(at + 1, data.len());
        let clear = 1usize << bits;
        let fresh = || -> Vec<Vec<u8>> { (0..clear + 2).map(|c| vec![c as u8]).collect() };
        let (mut table, mut width, mut last) = (fresh(), usize::from(bits) + 1, None::<usize>);
        let (mut out, mut pos) = (Vec::new(), 0);
        loop {
            let code = (0..width).fold(0, |c, b| {
                c | usize::from(packed[(pos + b) / 8] >> ((pos + b) % 8) & 1) << b
            });
            pos += width;
            if code == clear {
                (table, width, last) = (fresh(), usize::from(bits) + 1, None);
                continue;
            }
            if code == clear + 1 {
                assert_eq!(pos.div_ceil(8), packed.len());
                return out;
            }
            if let Some(last) = last.filter(|_| table.len() < 4096) {
                let next = table.get(code).unwrap_or(&table[last])[0];
                let mut longer = table[last].clone();
                longer.push(next);
                table.push(longer);
                if table.len() == 1 << width && width < 12 {
                    width += 1;
                }
            }
            out.extend_from_slice(&table[code]);
            last = Some(code);
        }
    }

    #[test]
    fn gif_lzw_gives_back_every_pixel() {
        let mut lzw = Lzw::default();
        let mut seed = 1u32;
        let mut noise = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        };
        for bits in 2..=8u8 {
            let mask = (1u16 << bits) as u8;
            let mask = mask.wrapping_sub(1);
            let flat = vec![mask; 70_000];
            let grain: Vec<u8> = (0..70_000).map(|_| noise() & mask).collect();
            // Calm, then grain: the full table has to be thrown away on the way.
            let mixed = [&flat[..], &grain[..], &flat[..]].concat();
            for pixels in [&flat[..0], &flat[..1], &flat[..], &grain[..], &mixed[..]] {
                let mut data = Vec::new();
                lzw.write(&mut data, pixels, bits).expect("compress");
                assert!(decode(&data) == pixels, "{bits} bits, {}", pixels.len());
            }
        }
    }
}
