// A puzzle's number: 40 bits written as 8 characters, without the letters that
// look like others (i, l, o, u). It's text because it goes in links and people
// read it out. A seed must keep giving the same puzzle, or old links break.
const DIGITS = '0123456789abcdefghjkmnpqrstvwxyz';

export function randomSeed() {
  const bytes = crypto.getRandomValues(new Uint8Array(8));
  return Array.from(bytes, b => DIGITS[b & 31]).join('');
}

// The number the generators take, or null if the text isn't a seed.
export function seedNumber(text) {
  if (!/^[0-9a-hjkmnp-tv-z]{8}$/.test(text)) return null;
  return [...text].reduce((n, c) => n * 32n + BigInt(DIGITS.indexOf(c)), 0n);
}
