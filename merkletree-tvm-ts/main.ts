import { Address, Builder, Dictionary, Slice } from '@ton/core';
import { MerkleTree } from './src/merkle-tree';

export type TokenDistributorEntry = {
  address: Address;
  claimableAmount: bigint;
  claimableTimestamp: number;
};

export const tokenDistributorEntryValue = {
  serialize: (src: TokenDistributorEntry, buidler: Builder) => {
    buidler
      .storeAddress(src.address)
      .storeCoins(src.claimableAmount)
      .storeUint(src.claimableTimestamp, 32);
  },
  parse: (src: Slice) => {
    return {
      address: src.loadAddress(),
      claimableAmount: src.loadCoins(),
      claimableTimestamp: src.loadUint(32),
    };
  },
};

const dict: Dictionary<bigint, TokenDistributorEntry> = Dictionary.empty(
  Dictionary.Keys.BigUint(64),
  tokenDistributorEntryValue
);

for (let i = 0; i < 10000; i++) {
  dict.set(BigInt(i), {
    address: Address.parse('0QBzRf0ZUytaQbRd2A--Ha-zQpjZE_S4PVl2WLwF40oudRfH'),
    claimableAmount: BigInt(100 + i),
    claimableTimestamp: 0,
  });
}
console.time('MerkleTree');
const mt = new MerkleTree<TokenDistributorEntry>(dict);

const root = mt.getMerkleRoot();
console.timeEnd('MerkleTree');

let proof: any;
console.time('MerkleTreeProof');
for (let i = 0; i < 100000; i++) {
  proof = mt.getMerkleProof(BigInt(1));
}
console.timeEnd('MerkleTreeProof');

console.log('Root: ', root, 'Proof: ', proof);

// Count: 10,000
// MerkleTree: 230.037ms
// MerkleTreeProof: 28.229s
