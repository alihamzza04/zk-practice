use anchor_lang::prelude::*;
use crate::state::*;
use solana_program::keccak;

pub fn handle_claim(
    ctx: Context<Claim>,
    proof: Vec<[u8; 32]>,
    nullifier: [u8; 32],
) -> Result<()> {
    // 1. Stop double claims
    require!(
        !ctx.accounts.nullifier_registry.used_nullifiers.contains(&nullifier),
        CustomError::AlreadyClaimed
    );

    // 2. Walk up the tree using the proof
    let mut current = keccak::hash(&ctx.accounts.leaf_data).to_bytes();
    for sibling in proof.iter() {
        let mut combined = Vec::with_capacity(64);
        combined.extend_from_slice(&current);
        combined.extend_from_slice(sibling);
        current = keccak::hash(&combined).to_bytes();
    }

    // 3. Check final hash matches root
    require!(
        current == ctx.accounts.config.merkle_root,
        CustomError::InvalidProof
    );

    // 4. Lock nullifier & proceed
    ctx.accounts.nullifier_registry.used_nullifiers.push(nullifier);
    
    msg!("Claim verified. Nullifier recorded.");
    Ok(())
}

#[derive(Accounts)]
pub struct Claim<'info> {
    pub user: Signer<'info>,
    #[account(mut)]
    pub config: Account<'info, ClaimConfig>,
    #[account(mut)]
    pub nullifier_registry: Account<'info, NullifierRegistry>,
    pub leaf_data: AccountInfo<'info>,
}

#[error_code]
pub enum CustomError {
    #[msg("Nullifier already used")]
    AlreadyClaimed,
    #[msg("Proof does not match root")]
    InvalidProof,
}