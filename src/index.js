// The Worker's entry point: everything to do with the web, in plain JavaScript.
// The puzzle code, compiled to WebAssembly, only makes puzzles. There are two
// versions, and the player picks: Rust (src/lib.rs) and Blood (blood/).
//
// Why not route in Rust: most requests that get this far are scanners asking
// for paths like /env.js. Answering those in wasm on a freshly started Worker
// often took more than the free plan's 10 ms of CPU.
//
// The wasm is loaded here, at the top level, on purpose. Startup CPU isn't
// counted against a request; loading it in fetch() would move that cost into
// a player's first puzzle.
import rustWasm from '../build/index_bg.wasm';
import { initSync, puzzle_line } from '../build/index.js';
import bloodWasm from '../blood/puzzle.wasm';
import { bloodPuzzles } from './blood.js';
import { randomSeed, seedNumber } from './seed.js';

initSync({ module: rustWasm });

// Blood is pre-alpha, so the game never depends on it: if it can't load or
// make a puzzle, Rust makes one instead, and `engine` in the response says so.
let bloodLine = null;
try {
  bloodLine = bloodPuzzles(bloodWasm);
} catch (err) {
  console.error('blood did not load:', err);
}

// Both take a 64-bit seed and return the puzzle's 81 characters, the
// solution's 81, then a digit for the level. The same seed gives the same
// puzzle and level in both.
const LEVELS = ['easy', 'medium', 'hard', 'expert'];
function makeLine(engine, seed) {
  if (engine === 'blood' && bloodLine) {
    try {
      return ['blood', bloodLine(seed)];
    } catch (err) {
      console.error('blood failed:', err);
    }
  }
  return ['rust', puzzle_line(seed)];
}

// The response the page expects. `ref` is the solution in base64, which hides
// it from a glance; it doesn't protect it.
// A link to a puzzle asks for its seed; otherwise it's a new one.
function newPuzzle(wanted, seed = randomSeed()) {
  const number = seedNumber(seed);
  if (number === null) return Response.json({ error: 'not a seed' }, { status: 400 });
  const [engine, line] = makeLine(wanted, number);
  const puzzle = line.slice(0, 81);
  const blanks = puzzle.split('.').length - 1;
  return Response.json({
    metrics: { counts: { blanks, clues: 81 - blanks } },
    puzzle,
    ref: btoa(line.slice(81, 162)),
    tag: 'cloudflare',
    engine,
    seed,
    level: LEVELS[line[162]],
  });
}

// The API is for the game page only. A browser's fetch() from the page
// sends `Sec-Fetch-Site: same-origin`; a tab, another site or curl doesn't.
// Browsers too old to send Sec-Fetch-* fall back to a same-host Referer.
// Headers can be forged, so this keeps casual callers out; it isn't auth.
function fromThePage(request, url) {
  const site = request.headers.get('Sec-Fetch-Site');
  if (site !== null) return site === 'same-origin';
  const referer = request.headers.get('Referer');
  return URL.canParse(referer) && new URL(referer).hostname === url.hostname;
}

// Any path that isn't a file in public/, and any API call that didn't come
// from the page, gets a real 404, so a probe like /env.js or a direct
// request for /api/puzzle doesn't look like something that exists. The body is
// public/404.html, which the assets binding serves for a missing path
// (not_found_handling in wrangler.jsonc).
async function notFoundPage(request, env) {
  const page = await env.ASSETS.fetch(request.url);
  return new Response(page.body, {
    status: 404,
    headers: {
      'Content-Type': 'text/html; charset=utf-8',
      'Cache-Control': 'no-store',
      'X-Robots-Tag': 'noindex',
    },
  });
}

export default {
  fetch(request, env) {
    if (request.method !== 'GET' && request.method !== 'HEAD') {
      return new Response(null, { status: 405, headers: { Allow: 'GET, HEAD' } });
    }
    const url = new URL(request.url);
    if (url.pathname === '/api/puzzle' && fromThePage(request, url)) {
      return newPuzzle(url.searchParams.get('engine'), url.searchParams.get('seed') ?? undefined);
    }
    return notFoundPage(request, env);
  },
};
