pub mod merkletree;

use std::iter::Iterator;
use wasm_bindgen::prelude::*;
use merkletree::*;
use js_sys::{Array, Uint8Array};

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub struct MerkleTreeWasm {
    tree: merkletree::MerkleTree,
}

#[wasm_bindgen]
impl MerkleTreeWasm {
    #[wasm_bindgen(constructor)]
    pub fn new(items: Array) -> MerkleTreeWasm {
        let elements: Vec<Vec<u8>> = items.iter()
            .map(|js_val| Uint8Array::new(&js_val).to_vec())
            .collect();
        let tree = MerkleTree::new(elements);
        MerkleTreeWasm { tree }
    }

    pub fn get_hex_root(&self) -> String {
        self.tree.get_hex_root()
    }

    pub fn get_proof(&self, element: &[u8]) -> Array {
        let proofs = self.tree.get_proof(element);

        let arr = proofs.iter().map(|x| {
            let h = hex::encode(x);
            JsValue::from(h)
        }).collect();

        arr

        // let js_array = Array::new();
        //
        // for proof in proofs {
        //     let string = String::from_utf8_lossy(&proof).to_string();
        //     js_array.push(&JsValue::from_str(&string));
        // }
        //
        // js_array
    }
}
