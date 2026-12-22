use num_bigint::BigUint;
use std::collections::HashMap;
use std::hash::Hash;
use tonlib_core::cell::{dict::{predefined_writers::val_writer_unsigned_min_size, predefined_readers::{
    key_reader_u8, val_reader_uint,
}}, CellBuilder};
use anyhow::{Result};

fn main() -> anyhow::Result<()> {
    println!("Hello, world!");

    let data = HashMap::from([
        (0u16, BigUint::from(4u32)),
        (1, BigUint::from(5u32)),
        (2, BigUint::from(6u32)),
        (10u16, BigUint::from(7u32)),
        (127, BigUint::from(8u32)),
    ]);

    let mut builder = CellBuilder::new();

    let key_len_bits = 8;
    builder.store_dict(key_len_bits, val_writer_unsigned_min_size, data.clone())?;
    let dict_cell = builder.build()?;

    let parsed = dict_cell
        .parser()
        .load_dict(key_len_bits, key_reader_u8, val_reader_uint);

    let hash = hex::encode(dict_cell.cell_hash());
    println!("{:?}", hash);
    Ok(())
}
