//! Bitmask generation for mutating 64-bit LGP programs.

use crate::{lgp_instruction::NB_MUTATED_BITS, pcgrng::PCGRng};

/// Generates a 64-bit mask to be XORed with a [`crate::lgp_program::Program`].
///
/// Picks [`NB_MUTATED_BITS`] random bit positions in `0..64` and sets them to 1
/// (so the mask has between 1 and `NB_MUTATED_BITS` bits set if the same index is picked twice).
pub fn gen_mask(rng: &mut PCGRng) -> u64 {
    let mut mask: u64 = 0;
    let _k = NB_MUTATED_BITS;
    for _i in 0.._k {
        let rand_ind = (rng.next_u32() % 64) as i32;
        mask |= 1u64 << rand_ind;
    }
    mask
}
