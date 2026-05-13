use anchor_lang::prelude::*;

#[account]
pub struct ClaimConfig {
    pub merkle_root: [u8; 32],
    pub authority: Pubkey,
}

#[account]
pub struct NullifierRegistry {
    pub used_nullifiers: Vec<[u8; 32]>, // Learning only. Prod uses PDAs or bloom filters.
}