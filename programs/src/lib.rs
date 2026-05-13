use anchor_lang::prelude::*;
use crate::instructions::*;
use crate::state::*;

declare_id!("F7zD1Tbrq4ssfB55T2eZeZipuBoDjSqUQbfteHK8nxVH");

#[program]
pub mod zk_practice {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn claim(ctx: Context<Claim>, proof: Vec<[u8; 32]>, nullifier: [u8; 32]) -> Result<()> {
        instructions::handle_claim(ctx, proof, nullifier)
    }
}

#[derive(Accounts)]
pub struct Initialize {}
