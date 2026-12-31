// Calls the Blood module, which writes its answer into a buffer we give it.
export function bloodPuzzles(wasm) {
  const blood = new WebAssembly.Instance(wasm).exports;
  blood.__wasm_call_ctors?.();
  const at = blood.blood_alloc(162, 16) >>> 0;
  if (!at) throw new Error('no memory for the puzzle');
  const text = new TextDecoder();
  return seed => {
    const n = blood.puzzle_line(seed, at, 162);
    // After an error inside Blood, the call returns 0.
    if (n !== 162) throw new Error('no puzzle');
    return text.decode(new Uint8Array(blood.memory.buffer, at, n));
  };
}
