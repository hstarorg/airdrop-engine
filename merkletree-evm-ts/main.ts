import { bufferToHex, keccak256 } from 'ethereumjs-util';
import { MerkleTree } from './merkle-tree';

function main() {
  let elements = ['A', 'B', 'C', 'D'].map((x) => keccak256(Buffer.from(x)));

  let tree = new MerkleTree(elements, keccak256, bufferToHex);

  console.log('Root: ', tree.getHexRoot());
  let proof = tree.getHexProof(keccak256(Buffer.from('A')));
  console.log('Proof for A: ', proof);
}

main();

// Root:  0x3b48f115a5f3ac1902fb5880811b0a6e6f21a4c8d6cc2deb4160ab36fb1b8d90
// Proof for A:  [
//   '0x017e667f4b8c174291d1543c466717566e206df1bfd6f30271055ddafdb18f72',
//   '0x5adf577b9af624bc23b2a234d85775a53611d6284b5325d98bce8ef92ed40a8b'
// ]