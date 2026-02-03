use super::transaction::Transaction;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Serialize, Deserialize)]
pub struct Block {
    pub index: u32,
    pub nonce: u64,
    pub timestamp: u64,
    pub transactions: Vec<Transaction>,
    pub previous_hash: String,
}

impl Block {
    pub fn new(
        index: u32,
        nonce: u64,
        timestamp: u64,
        transactions: Vec<Transaction>,
        previous_hash: String,
    ) -> Self {
        Self {
            index,
            nonce,
            timestamp,
            transactions,
            previous_hash,
        }
    }

    pub fn serialize(&self) -> String {
        serde_json::to_string(self).unwrap()
    }

    pub fn compute_hash(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.serialize());
        format!("{:x}", hasher.finalize())
    }

    pub fn mine(&mut self, difficulty: usize) {
        let prefix = "0".repeat(difficulty);

        while !self.compute_hash().starts_with(&prefix) {
            self.nonce += 1;
        }
    }
}
