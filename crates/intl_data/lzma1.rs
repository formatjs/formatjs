//! Minimal, fast, zero-dependency in-memory LZMA1 decoder (`lc=3, lp=0, pb=2`).
//!
//! Decodes directly from `&[u8]` into `Vec<u8>` without a separate dictionary
//! ring buffer, and supports early stopping at `limit` bytes when only a prefix
//! of a chunk is needed.

const LC: u32 = 3;
const LP: u32 = 0;
const PB: u32 = 2;
const EXPECTED_PROPS: u8 = ((PB * 5 + LP) * 9 + LC) as u8; // 0x5d

const NUM_POS_STATES: usize = 1 << PB;
const NUM_STATES: usize = 12;
const NUM_LEN_TO_POS_STATES: usize = 4;
const NUM_LIT_STATES: usize = 1 << (LC + LP);

const K_BIT_MODEL_TOTAL_BITS: u32 = 11;
const K_BIT_MODEL_TOTAL: u32 = 1 << K_BIT_MODEL_TOTAL_BITS;
const K_MOVE_BITS: u32 = 5;
const PROB_INIT: u16 = (K_BIT_MODEL_TOTAL / 2) as u16;
const MATCH_MIN_LEN: usize = 2;
const MAX_UNPACKED_SIZE: usize = 16 * 1024 * 1024;

struct RangeDecoder<'a> {
    input: &'a [u8],
    pos: usize,
    range: u32,
    code: u32,
}

impl<'a> RangeDecoder<'a> {
    fn new(input: &'a [u8]) -> Result<Self, String> {
        if input.len() < 5 {
            return Err("Truncated LZMA1 range coder header".into());
        }
        if input[0] != 0 {
            return Err("Invalid LZMA1 leading byte".into());
        }
        let code = u32::from_be_bytes([input[1], input[2], input[3], input[4]]);
        Ok(Self {
            input,
            pos: 5,
            range: u32::MAX,
            code,
        })
    }

    #[inline(always)]
    fn normalize(&mut self) {
        if self.range < 0x0100_0000 {
            self.range <<= 8;
            let b = self.input.get(self.pos).copied().unwrap_or(0);
            self.pos += 1;
            self.code = (self.code << 8) | u32::from(b);
        }
    }

    #[inline(always)]
    fn decode_bit(&mut self, prob: &mut u16) -> u32 {
        let p = u32::from(*prob);
        let bound = (self.range >> K_BIT_MODEL_TOTAL_BITS) * p;
        let bit = if self.code < bound {
            self.range = bound;
            *prob = (p + ((K_BIT_MODEL_TOTAL - p) >> K_MOVE_BITS)) as u16;
            0
        } else {
            self.range -= bound;
            self.code -= bound;
            *prob = (p - (p >> K_MOVE_BITS)) as u16;
            1
        };
        self.normalize();
        bit
    }

    #[inline(always)]
    fn decode_direct_bits(&mut self, mut num_bits: u32) -> u32 {
        let mut res = 0u32;
        while num_bits > 0 {
            num_bits -= 1;
            self.range >>= 1;
            let t = self.code.wrapping_sub(self.range) >> 31;
            self.code = self.code.wrapping_sub(self.range & t.wrapping_sub(1));
            res = (res << 1) | (1 - t);
            self.normalize();
        }
        res
    }

    #[inline(always)]
    fn decode_bit_tree(&mut self, probs: &mut [u16], num_bits: u32) -> u32 {
        let mut m = 1usize;
        for _ in 0..num_bits {
            m = (m << 1) | (self.decode_bit(&mut probs[m]) as usize);
        }
        (m - (1 << num_bits)) as u32
    }

    #[inline(always)]
    fn decode_bit_tree_reverse(&mut self, probs: &mut [u16], offset: usize, num_bits: u32) -> u32 {
        let mut m = 1usize;
        let mut symbol = 0u32;
        for i in 0..num_bits {
            let bit = self.decode_bit(&mut probs[offset + m]);
            m = (m << 1) | (bit as usize);
            symbol |= bit << i;
        }
        symbol
    }
}

struct LenDecoder {
    choice: u16,
    choice2: u16,
    low: [[u16; 8]; NUM_POS_STATES],
    mid: [[u16; 8]; NUM_POS_STATES],
    high: [u16; 256],
}

impl LenDecoder {
    fn new() -> Self {
        Self {
            choice: PROB_INIT,
            choice2: PROB_INIT,
            low: [[PROB_INIT; 8]; NUM_POS_STATES],
            mid: [[PROB_INIT; 8]; NUM_POS_STATES],
            high: [PROB_INIT; 256],
        }
    }

    #[inline(always)]
    fn decode(&mut self, rc: &mut RangeDecoder<'_>, pos_state: usize) -> usize {
        if rc.decode_bit(&mut self.choice) == 0 {
            MATCH_MIN_LEN + rc.decode_bit_tree(&mut self.low[pos_state], 3) as usize
        } else if rc.decode_bit(&mut self.choice2) == 0 {
            MATCH_MIN_LEN + 8 + rc.decode_bit_tree(&mut self.mid[pos_state], 3) as usize
        } else {
            MATCH_MIN_LEN + 16 + rc.decode_bit_tree(&mut self.high, 8) as usize
        }
    }
}

/// Decompress a standard 13-byte-header LZMA1 stream, stopping once at least
/// `limit` bytes have been produced (or the full `unpacked_size` is reached).
pub(crate) fn decompress_up_to(input: &[u8], limit: usize) -> Result<Vec<u8>, String> {
    if input.len() < 13 {
        return Err("Truncated LZMA1 header".into());
    }
    if input[0] != EXPECTED_PROPS {
        return Err(format!("Unsupported LZMA1 props byte {:#x}", input[0]));
    }
    let unpacked_u64 = u64::from_le_bytes(input[5..13].try_into().unwrap());
    let unpacked_size = usize::try_from(unpacked_u64)
        .ok()
        .filter(|&n| n <= MAX_UNPACKED_SIZE)
        .ok_or_else(|| format!("Invalid LZMA1 unpacked size {unpacked_u64}"))?;

    let target_len = unpacked_size.min(limit);
    let mut out = Vec::with_capacity(target_len);
    if target_len == 0 {
        return Ok(out);
    }

    let mut rc = RangeDecoder::new(&input[13..])?;

    let mut is_match = [[PROB_INIT; NUM_POS_STATES]; NUM_STATES];
    let mut is_rep = [PROB_INIT; NUM_STATES];
    let mut is_rep0 = [PROB_INIT; NUM_STATES];
    let mut is_rep0_long = [[PROB_INIT; NUM_POS_STATES]; NUM_STATES];
    let mut is_rep1 = [PROB_INIT; NUM_STATES];
    let mut is_rep2 = [PROB_INIT; NUM_STATES];
    let mut lit_probs = [[PROB_INIT; 0x300]; NUM_LIT_STATES];
    let mut pos_slot_probs = [[PROB_INIT; 64]; NUM_LEN_TO_POS_STATES];
    let mut pos_special = [PROB_INIT; 115];
    let mut pos_align = [PROB_INIT; 16];
    let mut match_len_dec = LenDecoder::new();
    let mut rep_len_dec = LenDecoder::new();

    let mut state: usize = 0;
    let mut reps: [u32; 4] = [0; 4];

    while out.len() < target_len {
        let pos_state = out.len() & (NUM_POS_STATES - 1);
        if rc.decode_bit(&mut is_match[state][pos_state]) == 0 {
            let prev_byte = out.last().copied().unwrap_or(0);
            let lit_state = (prev_byte >> (8 - LC)) as usize;
            let probs = &mut lit_probs[lit_state];
            let mut symbol = 1usize;
            if state >= 7 {
                let rep0_dist = (reps[0] as usize) + 1;
                if rep0_dist > out.len() {
                    return Err("LZMA1 invalid literal match distance".into());
                }
                let mut match_byte = out[out.len() - rep0_dist] as usize;
                while symbol < 0x100 {
                    let match_bit = (match_byte >> 7) & 1;
                    match_byte <<= 1;
                    let bit = rc.decode_bit(&mut probs[((1 + match_bit) << 8) + symbol]) as usize;
                    symbol = (symbol << 1) | bit;
                    if match_bit != bit {
                        while symbol < 0x100 {
                            symbol = (symbol << 1) | (rc.decode_bit(&mut probs[symbol]) as usize);
                        }
                        break;
                    }
                }
            } else {
                while symbol < 0x100 {
                    symbol = (symbol << 1) | (rc.decode_bit(&mut probs[symbol]) as usize);
                }
            }
            out.push((symbol - 0x100) as u8);
            state = if state < 4 {
                0
            } else if state < 10 {
                state - 3
            } else {
                state - 6
            };
        } else {
            let len = if rc.decode_bit(&mut is_rep[state]) == 1 {
                if rc.decode_bit(&mut is_rep0[state]) == 0 {
                    if rc.decode_bit(&mut is_rep0_long[state][pos_state]) == 0 {
                        state = if state < 7 { 9 } else { 11 };
                        let dist = (reps[0] as usize) + 1;
                        if dist > out.len() {
                            return Err("LZMA1 invalid shortrep distance".into());
                        }
                        let b = out[out.len() - dist];
                        out.push(b);
                        continue;
                    }
                } else {
                    let dist = if rc.decode_bit(&mut is_rep1[state]) == 0 {
                        reps[1]
                    } else {
                        let d = if rc.decode_bit(&mut is_rep2[state]) == 0 {
                            reps[2]
                        } else {
                            let d3 = reps[3];
                            reps[3] = reps[2];
                            d3
                        };
                        reps[2] = reps[1];
                        d
                    };
                    reps[1] = reps[0];
                    reps[0] = dist;
                }
                state = if state < 7 { 8 } else { 11 };
                rep_len_dec.decode(&mut rc, pos_state)
            } else {
                reps[3] = reps[2];
                reps[2] = reps[1];
                reps[1] = reps[0];
                let len = match_len_dec.decode(&mut rc, pos_state);
                state = if state < 7 { 7 } else { 10 };
                let len_state = (len - MATCH_MIN_LEN).min(NUM_LEN_TO_POS_STATES - 1);
                let slot = rc.decode_bit_tree(&mut pos_slot_probs[len_state], 6);
                let dist = if slot < 4 {
                    slot
                } else {
                    let footer_bits = (slot >> 1) - 1;
                    let base = (2 | (slot & 1)) << footer_bits;
                    if slot < 14 {
                        base + rc.decode_bit_tree_reverse(
                            &mut pos_special,
                            (base - slot) as usize,
                            footer_bits,
                        )
                    } else {
                        let high = rc.decode_direct_bits(footer_bits - 4) << 4;
                        let low = rc.decode_bit_tree_reverse(&mut pos_align, 0, 4);
                        base + high + low
                    }
                };
                reps[0] = dist;
                len
            };

            let dist = (reps[0] as usize) + 1;
            if dist > out.len() {
                return Err("LZMA1 invalid match distance".into());
            }
            let copy_len = len.min(target_len - out.len());
            if dist >= copy_len {
                let src = out.len() - dist;
                out.extend_from_within(src..src + copy_len);
            } else {
                for _ in 0..copy_len {
                    let b = out[out.len() - dist];
                    out.push(b);
                }
            }
        }
    }

    Ok(out)
}
