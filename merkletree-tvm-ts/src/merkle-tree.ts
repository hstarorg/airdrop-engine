import { beginCell, Cell, Dictionary } from '@ton/core';
import { TonMerkleTreeHelper } from './TonMerkleTreeHelper';

export class MerkleTree<T> {
  private readonly dictCell: Cell;
  private readonly helper: TonMerkleTreeHelper = new TonMerkleTreeHelper();
  constructor(private readonly dict: Dictionary<bigint, T>) {
    this.dictCell = beginCell().storeDictDirect(dict).endCell();
  }

  getMerkleRoot(): bigint {
    // 构建 merkle root
    const merkleRoot = BigInt('0x' + this.dictCell.hash().toString('hex'));
    return merkleRoot;
  }

  getMerkleProof(key: bigint): { proofHash: string; proofBoc: string } {
    // 获取 merkle proof
    const leafProof = this.helper.generateMerkleProof(
      this.dictCell,
      key,
      Dictionary.Keys.BigUint(64)
    );
    return {
      proofHash: leafProof.hash().toString('hex'),
      proofBoc: leafProof.toBoc().toString('base64'),
    };
  }
}
