// Calls the Blood module, which writes its answer into a buffer we give it.
// 81 characters of puzzle, 81 of solution and 1 for the level.
const LENGTH = 163;

export function bloodPuzzles(wasm) {
  const blood = new WebAssembly.Instance(wasm).exports;
  blood.__wasm_call_ctors?.();
  const at = blood.blood_alloc(LENGTH, 16) >>> 0;
  if (!at) throw new Error('no memory for the puzzle');
  const text = new TextDecoder();
  return seed => {
    const n = blood.puzzle_line(seed, at, LENGTH);
    // After an error inside Blood, the call returns 0.
    if (n !== LENGTH) throw new Error('no puzzle');
    return text.decode(new Uint8Array(blood.memory.buffer, at, n));
  };
}
