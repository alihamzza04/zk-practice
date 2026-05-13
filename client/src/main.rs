use borsh::BorshSerialize;
use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};
use std::str::FromStr;

mod prover;
use prover::{derive_nullifier, ClaimArgs, MerkleTree};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rpc_url = "https://api.devnet.solana.com";
    let client = RpcClient::new(rpc_url.to_string());

    // Load your actual keypair here
    let payer = Keypair::new();
    let program_id = Pubkey::from_str("YOUR_PROGRAM_ID")?;

    // 1. Allowed wallets (32 bytes each)
    let allowed: Vec<[u8; 32]> = vec![
        // [pubkey1_bytes], [pubkey2_bytes], etc.
    ];

    let tree = MerkleTree::new(allowed.clone());

    // 2. Generate proof for user at index 0
    let user_idx = 0;
    let proof = tree.get_proof(user_idx);
    let nullifier = derive_nullifier(&allowed[user_idx]);

    // 3. Serialize instruction data
    let args = ClaimArgs { proof, nullifier };
    let mut data = borsh::to_vec(&"claim").unwrap(); // Anchor uses the function name as discriminator by default in v0.29+
    args.serialize(&mut data)?;

    // 4. Build transaction
    let accounts = vec![
        AccountMeta::new(payer.pubkey(), true),
        AccountMeta::new(Pubkey::from_str("CONFIG_PDA")?, false),
        AccountMeta::new(Pubkey::from_str("REGISTRY_PDA")?, false),
        AccountMeta::new_readonly(Pubkey::from_str("LEAF_ACCOUNT")?, false),
    ];

    let ix = Instruction::new_with_bytes(program_id, &data, accounts);
    let blockhash = client.get_latest_blockhash()?;
    let tx = Transaction::new_signed_with_payer(&[ix], Some(&payer.pubkey()), &[&payer], blockhash);

    let sig = client.send_and_confirm_transaction(&tx)?;
    println!("Tx confirmed: {}", sig);
    Ok(())
}
