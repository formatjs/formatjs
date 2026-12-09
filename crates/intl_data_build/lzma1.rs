//! Minimal, deterministic pure-Rust LZMA1 encoder (`lc=3, lp=0, pb=2`) for
//! build-time compression of compiled locale pool chunks.
//!
//! Produces standard 13-byte-header LZMA1 streams decoded at runtime by
//! `lzma-rs::lzma_decompress`.

const LC: u32 = 3;
const LP: u32 = 0;
const PB: u32 = 2;
const PROPS_BYTE: u8 = ((PB * 5 + LP) * 9 + LC) as u8; // 0x5d

const NUM_POS_STATES: usize = 1 << PB;
const NUM_STATES: usize = 12;
const NUM_LEN_TO_POS_STATES: usize = 4;
const NUM_LIT_STATES: usize = 1 << (LC + LP);

const K_BIT_MODEL_TOTAL_BITS: u32 = 11;
const K_BIT_MODEL_TOTAL: u32 = 1 << K_BIT_MODEL_TOTAL_BITS;
const K_MOVE_BITS: u32 = 5;
const PROB_INIT: u16 = (K_BIT_MODEL_TOTAL / 2) as u16;

const MATCH_MIN_LEN: usize = 2;
const MATCH_MAX_LEN: usize = 273;

const HASH_BITS: usize = 18;
const HASH_SIZE: usize = 1 << HASH_BITS;
const HASH3_BITS: usize = 16;
const HASH3_SIZE: usize = 1 << HASH3_BITS;
const HASH2_SIZE: usize = 1 << 16;
const MAX_CHAIN_LEN: usize = 256;
const MAX_CHAIN3_LEN: usize = 32;
const GOOD_MATCH_LEN: usize = 128;

struct RangeEncoder {
    out: Vec<u8>,
    low: u64,
    range: u32,
    cache_size: u64,
    cache: u8,
}

impl RangeEncoder {
    fn new(capacity: usize) -> Self {
        Self {
            out: Vec::with_capacity(capacity),
            low: 0,
            range: u32::MAX,
            cache_size: 1,
            cache: 0,
        }
    }

    #[inline]
    fn shift_low(&mut self) {
        let low_hi = (self.low >> 32) as u32;
        if low_hi != 0 || (self.low as u32) < 0xFF00_0000 {
            let mut temp = self.cache;
            loop {
                self.out.push(temp.wrapping_add(low_hi as u8));
                temp = 0xFF;
                self.cache_size -= 1;
                if self.cache_size == 0 {
                    break;
                }
            }
            self.cache = ((self.low as u32) >> 24) as u8;
        }
        self.cache_size += 1;
        self.low = u64::from((self.low as u32) << 8);
    }

    #[inline]
    fn encode_bit(&mut self, prob: &mut u16, bit: u32) {
        let p = u32::from(*prob);
        let bound = (self.range >> K_BIT_MODEL_TOTAL_BITS) * p;
        if bit == 0 {
            self.range = bound;
            *prob = (p + ((K_BIT_MODEL_TOTAL - p) >> K_MOVE_BITS)) as u16;
        } else {
            self.low += u64::from(bound);
            self.range -= bound;
            *prob = (p - (p >> K_MOVE_BITS)) as u16;
        }
        if self.range < 0x0100_0000 {
            self.range <<= 8;
            self.shift_low();
        }
    }

    #[inline]
    fn encode_direct_bits(&mut self, value: u32, mut num_bits: u32) {
        while num_bits > 0 {
            num_bits -= 1;
            self.range >>= 1;
            if ((value >> num_bits) & 1) != 0 {
                self.low += u64::from(self.range);
            }
            if self.range < 0x0100_0000 {
                self.range <<= 8;
                self.shift_low();
            }
        }
    }

    #[inline]
    fn encode_bit_tree(&mut self, probs: &mut [u16], num_bits: u32, symbol: u32) {
        let mut m = 1usize;
        for i in (0..num_bits).rev() {
            let bit = (symbol >> i) & 1;
            self.encode_bit(&mut probs[m], bit);
            m = (m << 1) | (bit as usize);
        }
    }

    #[inline]
    fn encode_bit_tree_reverse(
        &mut self,
        probs: &mut [u16],
        offset: usize,
        num_bits: u32,
        mut symbol: u32,
    ) {
        let mut m = 1usize;
        for _ in 0..num_bits {
            let bit = symbol & 1;
            self.encode_bit(&mut probs[offset + m], bit);
            m = (m << 1) | (bit as usize);
            symbol >>= 1;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        for _ in 0..5 {
            self.shift_low();
        }
        self.out
    }
}

struct LenEncoder {
    choice: u16,
    choice2: u16,
    low: [[u16; 8]; NUM_POS_STATES],
    mid: [[u16; 8]; NUM_POS_STATES],
    high: [u16; 256],
}

impl LenEncoder {
    fn new() -> Self {
        Self {
            choice: PROB_INIT,
            choice2: PROB_INIT,
            low: [[PROB_INIT; 8]; NUM_POS_STATES],
            mid: [[PROB_INIT; 8]; NUM_POS_STATES],
            high: [PROB_INIT; 256],
        }
    }

    fn encode(&mut self, rc: &mut RangeEncoder, len: usize, pos_state: usize) {
        let sym = (len - MATCH_MIN_LEN) as u32;
        if sym < 8 {
            rc.encode_bit(&mut self.choice, 0);
            rc.encode_bit_tree(&mut self.low[pos_state], 3, sym);
        } else if sym < 16 {
            rc.encode_bit(&mut self.choice, 1);
            rc.encode_bit(&mut self.choice2, 0);
            rc.encode_bit_tree(&mut self.mid[pos_state], 3, sym - 8);
        } else {
            rc.encode_bit(&mut self.choice, 1);
            rc.encode_bit(&mut self.choice2, 1);
            rc.encode_bit_tree(&mut self.high, 8, sym - 16);
        }
    }
}

#[inline]
fn pos_slot(dist: u32) -> u32 {
    if dist < 4 {
        dist
    } else {
        let bit = 31 - dist.leading_zeros();
        (bit << 1) + ((dist >> (bit - 1)) & 1)
    }
}

#[inline]
fn hash3(data: &[u8], pos: usize) -> usize {
    let v =
        (u32::from(data[pos])) | (u32::from(data[pos + 1]) << 8) | (u32::from(data[pos + 2]) << 16);
    ((v.wrapping_mul(2_654_435_761)) >> (32 - HASH3_BITS)) as usize
}

#[inline]
fn hash4(data: &[u8], pos: usize) -> usize {
    let v = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]);
    ((v.wrapping_mul(2_654_435_761)) >> (32 - HASH_BITS)) as usize
}

#[inline]
fn match_len(data: &[u8], a: usize, b: usize, max_len: usize) -> usize {
    let mut len = 0;
    while len + 8 <= max_len && data[a + len..a + len + 8] == data[b + len..b + len + 8] {
        len += 8;
    }
    while len < max_len && data[a + len] == data[b + len] {
        len += 1;
    }
    len
}

/// Compress `input` into a standard LZMA1 stream (13-byte header + range-coded body).
pub fn compress(input: &[u8]) -> Vec<u8> {
    let dict_size: u32 = input
        .len()
        .clamp(4096, 1 << 22)
        .next_power_of_two()
        .min(1 << 22) as u32;
    let dict_mask = (dict_size as usize) - 1;

    let mut rc = RangeEncoder::new(13 + input.len() / 2);
    // 13-byte LZMA1 header: props (1), dict_size (4 LE), unpacked_size (8 LE).
    rc.out.push(PROPS_BYTE);
    rc.out.extend_from_slice(&dict_size.to_le_bytes());
    rc.out
        .extend_from_slice(&(input.len() as u64).to_le_bytes());

    if input.is_empty() {
        return rc.finish();
    }

    let mut is_match = [[PROB_INIT; NUM_POS_STATES]; NUM_STATES];
    let mut is_rep = [PROB_INIT; NUM_STATES];
    let mut is_rep0 = [PROB_INIT; NUM_STATES];
    let mut is_rep0_long = [[PROB_INIT; NUM_POS_STATES]; NUM_STATES];
    let mut is_rep1 = [PROB_INIT; NUM_STATES];
    let mut is_rep2 = [PROB_INIT; NUM_STATES];
    let mut lit_probs = vec![[PROB_INIT; 0x300]; NUM_LIT_STATES];
    let mut pos_slot_probs = [[PROB_INIT; 64]; NUM_LEN_TO_POS_STATES];
    let mut pos_special = [PROB_INIT; 115];
    let mut pos_align = [PROB_INIT; 16];
    let mut match_len_enc = LenEncoder::new();
    let mut rep_len_enc = LenEncoder::new();

    let mut head = vec![u32::MAX; HASH_SIZE];
    let mut head3 = vec![u32::MAX; HASH3_SIZE];
    let mut head2 = vec![u32::MAX; HASH2_SIZE];
    let mut prev = vec![u32::MAX; dict_size as usize];
    let mut prev3 = vec![u32::MAX; dict_size as usize];

    let mut state: usize = 0;
    let mut reps: [u32; 4] = [0; 4];
    let mut pos: usize = 0;
    let n = input.len();

    let insert_hash = |p: usize,
                       head: &mut [u32],
                       head3: &mut [u32],
                       head2: &mut [u32],
                       prev: &mut [u32],
                       prev3: &mut [u32]| {
        if p + 2 <= n {
            let h2 = ((input[p] as usize) << 8) | (input[p + 1] as usize);
            head2[h2] = p as u32;
        }
        if p + 3 <= n {
            let h3 = hash3(input, p);
            prev3[p & dict_mask] = head3[h3];
            head3[h3] = p as u32;
        }
        if p + 4 <= n {
            let h = hash4(input, p);
            prev[p & dict_mask] = head[h];
            head[h] = p as u32;
        }
    };

    let better_match = |len: usize, dist: u32, best_len: usize, best_dist: u32| -> bool {
        if best_len == 0 {
            return true;
        }
        if len > best_len + 1 {
            return true;
        }
        if len == best_len + 1 {
            return dist < 128 || (dist >> 7) <= best_dist;
        }
        if len == best_len {
            return dist < best_dist;
        }
        if len + 1 == best_len {
            return best_dist >= 128 && dist < (best_dist >> 7);
        }
        false
    };

    let find_best_match = |p: usize,
                           head: &[u32],
                           head3: &[u32],
                           head2: &[u32],
                           prev: &[u32],
                           prev3: &[u32]|
     -> (usize, u32) {
        if p + 2 > n {
            return (0, 0);
        }
        let max_len = (n - p).min(MATCH_MAX_LEN);
        let min_pos = p.saturating_sub(dict_size as usize);
        let mut best_len = 0usize;
        let mut best_dist = 0u32;

        // Check nearest 2-byte match at very short distance (< 128).
        let h2 = ((input[p] as usize) << 8) | (input[p + 1] as usize);
        let c2 = head2[h2];
        if c2 != u32::MAX {
            let cand = c2 as usize;
            if cand >= min_pos && cand < p && p - cand <= 128 {
                let len = match_len(input, cand, p, max_len);
                if len >= 2 {
                    best_len = len;
                    best_dist = (p - cand - 1) as u32;
                }
            }
        }

        if p + 3 > n || best_len >= GOOD_MATCH_LEN || best_len >= max_len {
            return (best_len, best_dist);
        }

        // Check short 3-byte hash chain (distance <= 65536).
        let mut cur3 = head3[hash3(input, p)];
        let mut steps3 = 0usize;
        while cur3 != u32::MAX && steps3 < MAX_CHAIN3_LEN {
            let cand = cur3 as usize;
            if cand < min_pos || cand >= p || p - cand > 65536 {
                break;
            }
            if input[cand..cand + 3] == input[p..p + 3] {
                let len = match_len(input, cand, p, max_len);
                let dist = (p - cand - 1) as u32;
                if len >= 3 && better_match(len, dist, best_len, best_dist) {
                    best_len = len;
                    best_dist = dist;
                    if len >= GOOD_MATCH_LEN || len >= max_len {
                        return (best_len, best_dist);
                    }
                }
            }
            let next = prev3[cand & dict_mask];
            if next >= cur3 {
                break;
            }
            cur3 = next;
            steps3 += 1;
        }

        if p + 4 > n || best_len >= GOOD_MATCH_LEN || best_len >= max_len {
            return (best_len, best_dist);
        }

        let h = hash4(input, p);
        let mut cur = head[h];
        let mut steps = 0usize;
        while cur != u32::MAX && steps < MAX_CHAIN_LEN {
            let cand = cur as usize;
            if cand < min_pos || cand >= p {
                break;
            }
            if best_len < 4
                || (best_len < max_len
                    && input[cand + best_len] == input[p + best_len]
                    && input[cand..cand + 4] == input[p..p + 4])
                || (best_len >= 4 && input[cand..cand + 4] == input[p..p + 4])
            {
                let len = match_len(input, cand, p, max_len);
                let dist = (p - cand - 1) as u32;
                if len >= 4 && better_match(len, dist, best_len, best_dist) {
                    best_len = len;
                    best_dist = dist;
                    if len >= GOOD_MATCH_LEN || len >= max_len {
                        break;
                    }
                }
            }
            let next = prev[cand & dict_mask];
            if next >= cur {
                break;
            }
            cur = next;
            steps += 1;
        }
        (best_len, best_dist)
    };

    let encode_literal = |rc: &mut RangeEncoder,
                          lit_probs: &mut [[u16; 0x300]],
                          state: usize,
                          p: usize,
                          rep0: u32| {
        let prev_byte = if p > 0 { input[p - 1] } else { 0 };
        let lit_state = (prev_byte >> (8 - LC)) as usize;
        let probs = &mut lit_probs[lit_state];
        let cur_byte = input[p] as u32;
        let mut symbol = 1usize;
        if state >= 7 {
            let mut match_byte = input[p - 1 - rep0 as usize] as u32;
            for i in (0..8).rev() {
                let match_bit = (match_byte >> 7) & 1;
                match_byte <<= 1;
                let bit = (cur_byte >> i) & 1;
                rc.encode_bit(&mut probs[((1 + match_bit as usize) << 8) + symbol], bit);
                symbol = (symbol << 1) | (bit as usize);
                if match_bit != bit {
                    for j in (0..i).rev() {
                        let b = (cur_byte >> j) & 1;
                        rc.encode_bit(&mut probs[symbol], b);
                        symbol = (symbol << 1) | (b as usize);
                    }
                    return;
                }
            }
        } else {
            for i in (0..8).rev() {
                let bit = (cur_byte >> i) & 1;
                rc.encode_bit(&mut probs[symbol], bit);
                symbol = (symbol << 1) | (bit as usize);
            }
        }
    };

    while pos < n {
        let pos_state = pos & (NUM_POS_STATES - 1);
        let max_len = (n - pos).min(MATCH_MAX_LEN);

        // 1. Check rep0..rep3 matches at current position.
        let mut best_rep_idx: Option<usize> = None;
        let mut best_rep_len = 0usize;
        for (ri, &r) in reps.iter().enumerate() {
            let d = r as usize + 1;
            if d <= pos {
                let l = match_len(input, pos - d, pos, max_len);
                if l > best_rep_len {
                    best_rep_len = l;
                    best_rep_idx = Some(ri);
                }
            }
        }

        // 2. Find best normal match via hash chain before inserting current position.
        let (match_l, match_d) = find_best_match(pos, &head, &head3, &head2, &prev, &prev3);
        insert_hash(
            pos, &mut head, &mut head3, &mut head2, &mut prev, &mut prev3,
        );

        // 3. Choose between rep match, normal match (with 1-byte lazy check), shortrep, or literal.
        let use_rep = best_rep_len >= 2
            && (best_rep_len >= match_l || (best_rep_len + 1 >= match_l && match_d >= 128));

        if use_rep {
            let ri = best_rep_idx.unwrap();
            let rlen = best_rep_len;
            rc.encode_bit(&mut is_match[state][pos_state], 1);
            rc.encode_bit(&mut is_rep[state], 1);
            if ri == 0 {
                rc.encode_bit(&mut is_rep0[state], 0);
                rc.encode_bit(&mut is_rep0_long[state][pos_state], 1);
            } else {
                rc.encode_bit(&mut is_rep0[state], 1);
                let dist = reps[ri];
                if ri == 1 {
                    rc.encode_bit(&mut is_rep1[state], 0);
                } else {
                    rc.encode_bit(&mut is_rep1[state], 1);
                    if ri == 2 {
                        rc.encode_bit(&mut is_rep2[state], 0);
                    } else {
                        rc.encode_bit(&mut is_rep2[state], 1);
                        reps[3] = reps[2];
                    }
                    reps[2] = reps[1];
                }
                reps[1] = reps[0];
                reps[0] = dist;
            }
            rep_len_enc.encode(&mut rc, rlen, pos_state);
            state = if state < 7 { 8 } else { 11 };
            for p in (pos + 1)..(pos + rlen) {
                insert_hash(p, &mut head, &mut head3, &mut head2, &mut prev, &mut prev3);
            }
            pos += rlen;
            continue;
        }

        // Lazy evaluation: if normal match is short, check if pos+1 has a strictly better
        // rep match or normal match.
        let mut take_match =
            match_l >= 4 || (match_l == 3 && match_d < 65536) || (match_l == 2 && match_d < 128);
        if take_match && match_l < GOOD_MATCH_LEN && pos + 1 < n {
            let next_max = (n - (pos + 1)).min(MATCH_MAX_LEN);
            let mut next_rep_len = 0usize;
            for &r in &reps {
                let d = r as usize + 1;
                if d <= pos + 1 {
                    let l = match_len(input, pos + 1 - d, pos + 1, next_max);
                    if l > next_rep_len {
                        next_rep_len = l;
                    }
                }
            }
            if next_rep_len >= match_l && next_rep_len >= 2 {
                take_match = false;
            } else {
                let (next_l, next_d) =
                    find_best_match(pos + 1, &head, &head3, &head2, &prev, &prev3);
                if next_l > match_l + 1
                    || (next_l == match_l + 1 && (next_d < 128 || (next_d >> 2) < match_d))
                    || (next_l == match_l && next_d < (match_d >> 7))
                {
                    take_match = false;
                }
            }
        }

        if take_match {
            rc.encode_bit(&mut is_match[state][pos_state], 1);
            rc.encode_bit(&mut is_rep[state], 0);
            state = if state < 7 { 7 } else { 10 };
            match_len_enc.encode(&mut rc, match_l, pos_state);

            let len_state = (match_l - MATCH_MIN_LEN).min(NUM_LEN_TO_POS_STATES - 1);
            let slot = pos_slot(match_d);
            rc.encode_bit_tree(&mut pos_slot_probs[len_state], 6, slot);
            if slot >= 4 {
                let footer_bits = (slot >> 1) - 1;
                let base = (2 | (slot & 1)) << footer_bits;
                let dist_reduced = match_d - base;
                if slot < 14 {
                    rc.encode_bit_tree_reverse(
                        &mut pos_special,
                        (base - slot) as usize,
                        footer_bits,
                        dist_reduced,
                    );
                } else {
                    rc.encode_direct_bits(dist_reduced >> 4, footer_bits - 4);
                    rc.encode_bit_tree_reverse(&mut pos_align, 0, 4, dist_reduced & 0xF);
                }
            }

            reps[3] = reps[2];
            reps[2] = reps[1];
            reps[1] = reps[0];
            reps[0] = match_d;

            for p in (pos + 1)..(pos + match_l) {
                insert_hash(p, &mut head, &mut head3, &mut head2, &mut prev, &mut prev3);
            }
            pos += match_l;
            continue;
        }

        // Shortrep (1-byte rep0 match) when beneficial.
        if best_rep_len == 1 && best_rep_idx == Some(0) && pos > 0 {
            rc.encode_bit(&mut is_match[state][pos_state], 1);
            rc.encode_bit(&mut is_rep[state], 1);
            rc.encode_bit(&mut is_rep0[state], 0);
            rc.encode_bit(&mut is_rep0_long[state][pos_state], 0);
            state = if state < 7 { 9 } else { 11 };
            pos += 1;
            continue;
        }

        // Literal byte.
        rc.encode_bit(&mut is_match[state][pos_state], 0);
        encode_literal(&mut rc, &mut lit_probs, state, pos, reps[0]);
        state = if state < 4 {
            0
        } else if state < 10 {
            state - 3
        } else {
            state - 6
        };
        pos += 1;
    }

    rc.finish()
}
