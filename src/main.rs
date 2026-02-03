mod models;
mod utils;

use crate::models::Blockchain;

fn main() {
    let mut blockchain: Blockchain = Blockchain::new(1);

    blockchain.create_new_block();

    let blockchain_serialized = blockchain.serialize();
    println!("{}", blockchain_serialized);

    blockchain.create_new_block();

    let blockchain_serialized = blockchain.serialize();
    println!("{}", blockchain_serialized);

    let is_chain_valid = blockchain.is_chain_valid();
    println!(
        "Chain is {}",
        if is_chain_valid { "valid" } else { "invalid" }
    );
}
