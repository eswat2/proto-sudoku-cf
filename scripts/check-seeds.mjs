// Checks the seed text: valid, unique, and each a different number.
//   node scripts/check-seeds.mjs
import assert from 'node:assert/strict';
import { randomSeed, seedNumber } from '../src/seed.js';

assert.equal(seedNumber('00000000'), 0n);
assert.equal(seedNumber('0000001a'), 42n);
assert.equal(seedNumber('zzzzzzzz'), 2n ** 40n - 1n);
for (const bad of ['', 'abc', '0000000i', '0000000l', '0000000o', '0000000u', 'ABCDEFGH', '000000000', '0000000 ', '../../..']) {
  assert.equal(seedNumber(bad), null, bad);
}
const seen = new Set();
for (let i = 0; i < 100_000; i++) {
  const n = seedNumber(randomSeed());
  assert.ok(n !== null && n < 2n ** 40n);
  seen.add(n);
}
assert.ok(seen.size > 99_990);
console.log('seeds ok');
