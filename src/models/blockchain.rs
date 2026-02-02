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
        let genesis_block = Block::new(0, 0, vec![], String::from("0"));

        Self {
            chain: vec![genesis_block],
            difficulty,
        }
    }

    pub fn serialize(&self) -> String {
        serde_json::to_string(self).unwrap()
    }

    pub fn create_new_block(&mut self) {
        let last_block = self.chain.last().unwrap();

        let new_block = Block::new(
            last_block.index + 1,
            get_timestamp(),
            vec![],
            last_block.compute_hash(),
        );

        self.chain.push(new_block);
    }
}
