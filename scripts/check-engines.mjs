// Checks that the Rust and Blood builds make the same puzzle from each seed,
// and give it the same level.
//   node scripts/check-engines.mjs [how many]   (after a build)
import { readFileSync } from 'node:fs';
import { bloodPuzzles } from '../src/blood.js';
import { initSync, puzzle_line } from '../build/index.js';

const file = path => new WebAssembly.Module(readFileSync(new URL(path, import.meta.url)));
initSync({ module: file('../build/index_bg.wasm') });
const blood = bloodPuzzles(file('../blood/puzzle.wasm'));

const count = Number(process.argv[2] ?? 10_000);
const top = 2n ** 64n - 1n;
for (let i = 0; i < count; i++) {
  // Half counting up from 0, half spread over all 64 bits.
  const seed = i % 2 ? (BigInt(i) * 0x9e3779b97f4a7c15n) & top : BigInt(i / 2);
  const [a, b] = [puzzle_line(seed), blood(seed)];
  if (a !== b || !/^[1-9.]{81}[1-9]{81}[0-3]$/.test(a)) {
    console.error(`seed ${seed} differs\n  rust  ${a}\n  blood ${b}`);
    process.exit(1);
  }
}
console.log(`${count} seeds: Rust and Blood made the same puzzles, with the same levels`);
