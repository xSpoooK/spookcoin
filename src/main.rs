mod models;

use crate::models::{Block, Transaction};

fn main() {
    let tx1 = Transaction {
        from: "Satoshi".to_string(),
        to: "SpooK".to_string(),
        amount: 10.0,
    };

    let block: Block = Block::new(0, 123456789, vec![tx1], String::from("0000"));

    let serialize = block.serialize();
    println!("Block serialied: {}", serialize);

    let hash = block.compute_hash();
    println!("Block hash: {}", hash);
}
