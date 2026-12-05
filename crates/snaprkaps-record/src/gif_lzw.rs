//! Pure safe variable-width GIF LZW stream encoder (8-bit pixels -> 9..12-bit sub-blocks).

use std::io::{self, Write};

const CLEAR_CODE: u16 = 256;
const EOI_CODE: u16 = 257;
const FIRST_CODE: u16 = 258;
const MAX_TABLE: usize = 4096;
const EMPTY: u16 = u16::MAX;
const HASH_LEN: usize = 8192;

struct BitSubBlockWriter<'a, W: Write> {
    out: &'a mut W,
    acc: u32,
    bits: u8,
    block: Vec<u8>,
}

impl<'a, W: Write> BitSubBlockWriter<'a, W> {
    fn new(out: &'a mut W) -> Self {
        Self {
            out,
            acc: 0,
            bits: 0,
            block: Vec::with_capacity(255),
        }
    }

    fn write_code(&mut self, code: u16, width: u8) -> io::Result<()> {
        self.acc |= u32::from(code) << self.bits;
        self.bits += width;
        while self.bits >= 8 {
            self.block.push((self.acc & 0xFF) as u8);
            self.acc >>= 8;
            self.bits -= 8;
            if self.block.len() == 255 {
                self.flush_block()?;
            }
        }
        Ok(())
    }

    fn flush_block(&mut self) -> io::Result<()> {
        if !self.block.is_empty() {
            self.out.write_all(&[self.block.len() as u8])?;
            self.out.write_all(&self.block)?;
            self.block.clear();
        }
        Ok(())
    }

    fn finish(mut self) -> io::Result<()> {
        if self.bits > 0 {
            self.block.push((self.acc & 0xFF) as u8);
            self.acc = 0;
            self.bits = 0;
        }
        self.flush_block()?;
        self.out.write_all(&[0])
    }
}

pub fn encode_image_data(out: &mut impl Write, indices: &[u8]) -> io::Result<()> {
    // LZW minimum code size = 8 bits for 256-entry palette.
    out.write_all(&[8])?;
    let mut bw = BitSubBlockWriter::new(out);
    let mut keys = vec![u32::MAX; HASH_LEN];
    let mut vals = vec![EMPTY; HASH_LEN];
    let mut next_code = FIRST_CODE;
    let mut code_width = 9u8;

    bw.write_code(CLEAR_CODE, code_width)?;
    let Some((&first, rest)) = indices.split_first() else {
        bw.write_code(EOI_CODE, code_width)?;
        return bw.finish();
    };
    let mut prefix = u16::from(first);

    for &pixel in rest {
        let key = (u32::from(prefix) << 8) | u32::from(pixel);
        let slot = find_slot(&keys, key);
        let existing = vals[slot];
        if existing != EMPTY {
            prefix = existing;
            continue;
        }
        bw.write_code(prefix, code_width)?;
        if (next_code as usize) < MAX_TABLE {
            keys[slot] = key;
            vals[slot] = next_code;
            if next_code == (1u16 << code_width) && code_width < 12 {
                code_width += 1;
            }
            next_code += 1;
        } else {
            bw.write_code(CLEAR_CODE, code_width)?;
            keys.fill(u32::MAX);
            vals.fill(EMPTY);
            next_code = FIRST_CODE;
            code_width = 9;
        }
        prefix = u16::from(pixel);
    }

    bw.write_code(prefix, code_width)?;
    bw.write_code(EOI_CODE, code_width)?;
    bw.finish()
}

fn find_slot(keys: &[u32], key: u32) -> usize {
    let mut idx = ((key.wrapping_mul(2654435761)) >> 19) as usize & (HASH_LEN - 1);
    while keys[idx] != u32::MAX && keys[idx] != key {
        idx = (idx + 1) & (HASH_LEN - 1);
    }
    idx
}
