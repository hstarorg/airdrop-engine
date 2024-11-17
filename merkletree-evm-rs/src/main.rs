use merkletree_evm_rs::merkletree::{keccak256, MerkleTree};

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

// Root: 3b48f115a5f3ac1902fb5880811b0a6e6f21a4c8d6cc2deb4160ab36fb1b8d90
// Proof for A: ["017e667f4b8c174291d1543c466717566e206df1bfd6f30271055ddafdb18f72", "5adf577b9af624bc23b2a234d85775a53611d6284b5325d98bce8ef92ed40a8b"]
