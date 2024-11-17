use merkletree_evm::merkletree::{MerkleTree, keccak256};
use sha3::{Digest};

fn main() {
    let elements = vec![
        keccak256(b"A"),
        keccak256(b"B"),
        keccak256(b"C"),
        keccak256(b"D"),
    ];

    let tree = MerkleTree::new(elements);

    println!("Root: {}", tree.get_hex_root());
    let proof = tree.get_hex_proof(&keccak256(b"A"));
    println!("Proof for A: {:?}", proof);
}
