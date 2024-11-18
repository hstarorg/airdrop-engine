use rayon::prelude::*;
use sha3::{Digest, Keccak256};
use std::collections::HashMap;

pub fn keccak256(data: &[u8]) -> Vec<u8> {
    let mut hasher = Keccak256::new();
    hasher.update(data);
    hasher.finalize().to_vec()
}

fn sort_and_concat(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a <= b {
        [a, b].concat()
    } else {
        [b, a].concat()
    }
}
fn combined_hash(first: Option<&[u8]>, second: Option<&[u8]>) -> Vec<u8> {
    match (first, second) {
        (Some(f), Some(s)) => keccak256(&sort_and_concat(f, s)),
        (Some(f), None) | (None, Some(f)) => f.to_vec(),
        _ => panic!("Both inputs cannot be None"),
    }
}

#[derive(Debug)]
pub struct MerkleTree {
    // elements: Vec<Vec<u8>>,
    element_index_map: HashMap<String, usize>,
    layers: Vec<Vec<Vec<u8>>>,
}

impl MerkleTree {
    pub fn new(mut elements: Vec<Vec<u8>>) -> Self {
        elements.sort();
        elements.dedup();

        let element_index_map = elements
            .iter()
            .enumerate()
            .map(|(i, el)| (hex::encode(el), i))
            .collect();

        let layers = Self::build_layers(&elements);

        MerkleTree {
            element_index_map,
            layers,
        }
    }

    // normal version
    fn build_layers_old(elements: &[Vec<u8>]) -> Vec<Vec<Vec<u8>>> {
        if elements.is_empty() {
            panic!("Empty tree is not allowed");
        }

        let mut layers = vec![elements.to_vec()];
        while layers.last().unwrap().len() > 1 {
            let prev_layer = layers.last().unwrap();
            let mut next_layer = Vec::with_capacity((prev_layer.len() + 1) / 2);

            for chunk in prev_layer.chunks(2) {
                let hash = combined_hash(
                    Some(&chunk[0]),
                    if chunk.len() > 1 {
                        Some(&chunk[1])
                    } else {
                        None
                    },
                );
                next_layer.push(hash);
            }
            layers.push(next_layer);
        }
        layers
    }

    // Parallel optimization
    fn build_layers(elements: &[Vec<u8>]) -> Vec<Vec<Vec<u8>>> {
        if elements.is_empty() {
            panic!("Empty tree is not allowed");
        }

        let mut layers = vec![elements.to_vec()];
        while layers.last().unwrap().len() > 1 {
            let prev_layer = layers.last().unwrap();
            let next_layer: Vec<Vec<u8>> = prev_layer
                .par_chunks(2)
                .map(|chunk| {
                    combined_hash(
                        Some(&chunk[0]),
                        if chunk.len() > 1 {
                            Some(&chunk[1])
                        } else {
                            None
                        },
                    )
                })
                .collect();
            layers.push(next_layer);
        }
        layers
    }

    pub fn get_root(&self) -> &[u8] {
        &self.layers.last().unwrap()[0]
    }

    pub fn get_hex_root(&self) -> String {
        hex::encode(self.get_root())
    }

    pub fn get_proof(&self, element: &[u8]) -> Vec<Vec<u8>> {
        let mut proof = Vec::new();
        let mut index = *self
            .element_index_map
            .get(&hex::encode(element))
            .expect("Element does not exist in Merkle tree");

        for layer in &self.layers {
            let pair_index = if index % 2 == 0 { index + 1 } else { index - 1 };

            if pair_index < layer.len() {
                proof.push(layer[pair_index].clone());
            }

            index /= 2;
        }

        proof
    }

    pub fn get_hex_proof(&self, element: &[u8]) -> Vec<String> {
        self.get_proof(element)
            .iter()
            .map(|p| hex::encode(p))
            .collect()
    }
}
