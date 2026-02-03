use super::block::Block;
use crate::utils::get_timestamp;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Blockchain {
    pub chain: Vec<Block>,
    pub difficulty: usize,
}

impl Blockchain {
    pub fn new(difficulty: usize) -> Self {
        let genesis_block = Block::new(0, 0, 0, vec![], String::from("0"));

        Self {
            chain: vec![genesis_block],
            difficulty,
        }
    }

    pub fn serialize(&self) -> String {
        serde_json::to_string(self).unwrap()
    }

    pub fn create_new_block(&mut self) {
        let last_block = self.chain.last_mut().unwrap();

        last_block.mine(self.difficulty);

        let last_index = last_block.index;
        let last_hash = last_block.compute_hash();

        let new_block = Block::new(last_index + 1, 0, get_timestamp(), vec![], last_hash);

        self.chain.push(new_block);
    }

    pub fn is_chain_valid(&self) -> bool {
        let mut previous_hash = String::from("0");

        for block in &self.chain {
            if previous_hash != block.previous_hash {
                return false;
            }
            previous_hash = block.compute_hash();
        }
        true
    }
}
