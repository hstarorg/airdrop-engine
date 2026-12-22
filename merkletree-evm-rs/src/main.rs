use merkletree_evm_rs::merkletree::{keccak256, MerkleTree};
use std::time::Instant;
use merkletree_evm_rs::MerkleTreeWasm;

fn main() {
    let elements = vec![
        keccak256(b"a"),
        keccak256(b"b"),
        keccak256(b"c"),
        keccak256(b"d"),
    ];

    // let mut elements: Vec<Vec<u8>> = vec![];
    // for i in 0..=999999 {
    //     // 拼接 "A" 和数字的字节表示
    //     let mut input = b"A".to_vec(); // 将字节字符串转为 Vec<u8>
    //     input.extend(i.to_string().as_bytes()); // 拼接数字的字节表示
    //
    //     // 计算 keccak256 哈希
    //     elements.push(keccak256(&input).to_vec());
    // }

    // 开始计时
    let start = Instant::now();
    let tree = MerkleTree::new(elements);

    println!("Root: {}", tree.get_hex_root());

    // 计算并打印耗时
    let duration = start.elapsed();
    println!("Execution time: {:.2?}", duration);

    let proof = tree.get_hex_proof(&keccak256(b"A1"));
    println!("Proof for A: {:?}", proof);
}

// Root: 3b48f115a5f3ac1902fb5880811b0a6e6f21a4c8d6cc2deb4160ab36fb1b8d90
// Proof for A: ["017e667f4b8c174291d1543c466717566e206df1bfd6f30271055ddafdb18f72", "5adf577b9af624bc23b2a234d85775a53611d6284b5325d98bce8ef92ed40a8b"]
