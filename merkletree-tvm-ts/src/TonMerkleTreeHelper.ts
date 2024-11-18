import {
  beginCell,
  Cell,
  Dictionary,
  DictionaryKey,
  DictionaryKeyTypes,
  Slice,
} from '@ton/core';

function readUnaryLength(slice: Slice) {
  let res = 0;
  while (slice.loadBit()) {
    res++;
  }
  return res;
}

export class TonMerkleTreeHelper {
  private cellMap: Map<string, Cell> = new Map(); // 缓存哈希结果

  generateMerkleProof<K extends DictionaryKeyTypes, V>(
    dictCell: Cell,
    key: K,
    keyObject: DictionaryKey<K>
  ): Cell {
    return this.convertToMerkleProof(
      this.doGenerateMerkleProof(
        '',
        dictCell.beginParse(),
        keyObject.bits,
        keyObject.serialize(key).toString(2).padStart(keyObject.bits, '0')
      )
    );
  }

  private convertToPrunedBranch(c: Cell): Cell {
    const hashKey = c.hash().toString('hex') + '-pruned';
    if (this.cellMap.has(hashKey)) {
      return this.cellMap.get(hashKey)!;
    }

    const cell = new Cell({
      exotic: true,
      bits: beginCell()
        .storeUint(1, 8)
        .storeUint(1, 8)
        .storeBuffer(c.hash(0))
        .storeUint(c.depth(0), 16)
        .endCell()
        .beginParse()
        .loadBits(288),
    });
    this.cellMap.set(hashKey, cell);
    return cell;
  }

  private convertToMerkleProof(c: Cell): Cell {
    return new Cell({
      exotic: true,
      bits: beginCell()
        .storeUint(3, 8)
        .storeBuffer(c.hash(0))
        .storeUint(c.depth(0), 16)
        .endCell()
        .beginParse()
        .loadBits(280),
      refs: [c],
    });
  }

  private doGenerateMerkleProof(
    prefix: string,
    slice: Slice,
    n: number,
    key: string
  ): Cell {
    // Reading label
    const originalCell = slice.asCell();

    const lb0 = slice.loadBit() ? 1 : 0;
    let prefixLength = 0;
    let pp = prefix;

    if (lb0 === 0) {
      // Short label detected

      // Read
      prefixLength = readUnaryLength(slice);

      // Read prefix
      for (let i = 0; i < prefixLength; i++) {
        pp += slice.loadBit() ? '1' : '0';
      }
    } else {
      const lb1 = slice.loadBit() ? 1 : 0;
      if (lb1 === 0) {
        // Long label detected
        prefixLength = slice.loadUint(Math.ceil(Math.log2(n + 1)));
        for (let i = 0; i < prefixLength; i++) {
          pp += slice.loadBit() ? '1' : '0';
        }
      } else {
        // Same label detected
        const bit = slice.loadBit() ? '1' : '0';
        prefixLength = slice.loadUint(Math.ceil(Math.log2(n + 1)));
        for (let i = 0; i < prefixLength; i++) {
          pp += bit;
        }
      }
    }

    if (n - prefixLength === 0) {
      return originalCell;
    } else {
      const sl = originalCell.beginParse();
      let left = sl.loadRef();
      let right = sl.loadRef();
      // NOTE: Left and right branches are implicitly contain prefixes '0' and '1'
      if (!left.isExotic) {
        if (pp + '0' === key.slice(0, pp.length + 1)) {
          left = this.doGenerateMerkleProof(
            pp + '0',
            left.beginParse(),
            n - prefixLength - 1,
            key
          );
        } else {
          left = this.convertToPrunedBranch(left);
        }
      }
      if (!right.isExotic) {
        if (pp + '1' === key.slice(0, pp.length + 1)) {
          right = this.doGenerateMerkleProof(
            pp + '1',
            right.beginParse(),
            n - prefixLength - 1,
            key
          );
        } else {
          right = this.convertToPrunedBranch(right);
        }
      }

      return beginCell()
        .storeSlice(sl)
        .storeRef(left)
        .storeRef(right)
        .endCell();
    }
  }
}

export function batchGenerateMerkleProof(workerData: {
  dictCellBoc: string;
  start: number;
  end: number;
  indexArr: bigint[];
}): Record<string, { proofHash: string; proofBoc: string }> {
  const dictCell = Cell.fromBase64(workerData.dictCellBoc);
  const result: Record<string, { proofHash: string; proofBoc: string }> = {};
  const tonMerkleTreeHelper = new TonMerkleTreeHelper();
  console.log(
    `worker started, process: ${workerData.start} - ${workerData.end}`
  );
  for (let i = workerData.start; i <= workerData.end; i++) {
    const leafIdx = workerData.indexArr[i];
    const leafProof = tonMerkleTreeHelper.generateMerkleProof(
      dictCell,
      leafIdx,
      Dictionary.Keys.BigUint(64)
    );

    const proofHash = leafProof.hash().toString('hex');
    const proofBoc = leafProof.toBoc().toString('base64');

    result[String(i)] = { proofHash, proofBoc };
  }
  return result;
}
