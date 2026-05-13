use borsh::{BorshSerialize, BorshDeserialize};
use solana_sdk::keccak::hash as keccak_hash;

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct ClaimArgs {
    pub proof: Vec<[u8; 32]>,
    pub nullifier: [u8; 32],
}

pub struct MerkleTree {
    layers: Vec<Vec<[u8; 32]>>,
}

impl MerkleTree {
    pub fn new(leaves: Vec<[u8; 32]>) -> Self {
        let mut layers = vec![leaves];
        while layers.last().unwrap().len() > 1 {
            let current = layers.last().unwrap().clone();
            let mut next_layer = Vec::new();
            for chunk in current.chunks(2) {
                let left = &chunk[0];
                let right = if chunk.len() > 1 { &chunk[1] } else { left };
                next_layer.push(Self::hash_pair(left, right));
            }
            layers.push(next_layer);
        }
        Self { layers }
    }

    fn hash_pair(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
        let mut combined = Vec::with_capacity(64);
        combined.extend_from_slice(a);
        combined.extend_from_slice(b);
        keccak_hash(&combined).to_bytes()
    }

    pub fn get_root(&self) -> [u8; 32] {
        *self.layers.last().unwrap().first().unwrap()
    }

    pub fn get_proof(&self, index: usize) -> Vec<[u8; 32]> {
        let mut proof = Vec::new();
        let mut idx = index;
        for layer in &self.layers[..self.layers.len() - 1] {
            let sibling = if idx % 2 == 0 { idx + 1 } else { idx - 1 };
            if sibling < layer.len() {
                proof.push(layer[sibling]);
            }
            idx /= 2;
        }
        proof
    }
}

pub fn derive_nullifier(pubkey_bytes: &[u8]) -> [u8; 32] {
    keccak_hash(pubkey_bytes).to_bytes()
}