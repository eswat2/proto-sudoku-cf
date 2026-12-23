// The Worker's entry point: every route, in plain JavaScript. Only a puzzle
// request reaches the Rust code (src/lib.rs, compiled to WebAssembly).
//
// Why not route in Rust: most requests that get this far are scanners asking
// for paths like /env.js. Answering those in wasm on a freshly started Worker
// often took more than the free plan's 10 ms of CPU.
//
// The import is static on purpose. Startup CPU isn't counted against a
// request, so the wasm module is loaded there; a dynamic import() would move
// that cost into a player's first puzzle.
import Puzzles from '../build/index.js';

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
  fetch(request, env, ctx) {
    if (request.method !== 'GET' && request.method !== 'HEAD') {
      return new Response(null, { status: 405, headers: { Allow: 'GET, HEAD' } });
    }
    const url = new URL(request.url);
    if (url.pathname === '/api/puzzle' && fromThePage(request, url)) {
      return new Puzzles(ctx, env).fetch(request);
    }
    return notFoundPage(request, env);
  },
};
