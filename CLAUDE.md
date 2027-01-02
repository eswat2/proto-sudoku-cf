# CLAUDE.md

Guidance for Claude Code when working in this repository.

## What this is

`proto-sudoku` on Cloudflare Workers: a single-player sudoku page at
`sudoku.eswat2.app`, plus the puzzle API it calls. The puzzles come from our
own generator, written twice: in Rust (`src/*.rs`, the default) and in Blood
(`blood/`), a pre-alpha language. Both are compiled to WebAssembly; everything
to do with the web is in a small JavaScript router, `src/index.js`. The page is a
single-file vanilla web component in `public/index.html`, served by Workers
Static Assets.

It was ported from the local Actix server, which continues as the public
`eswat2/rust-sudoku-api`. This repo's history starts at a snapshot of that
server (tag `actix-final`), followed by the port.

**This repo is public.** Don't name private repos, local paths or internal
links in anything committed here: code, docs, commit messages.

## Layout

- `src/index.js`: the Worker's entry point and all its routing, in plain
  JavaScript. It answers `/api/puzzle` with a puzzle from the Rust or Blood code (`?engine=`) and
  builds the JSON itself (`newPuzzle()`), but only for the game page: `fromThePage()` wants `Sec-Fetch-Site: same-origin`, or
  a same-host `Referer` from browsers without Sec-Fetch-*. Anything else (a
  tab, another site, plain curl, any other path) gets a 404 with
  `public/404.html` as the body (`not_found_handling` in `wrangler.jsonc`),
  and methods other than GET and HEAD get 405. There are no CORS headers.
  The API was public with open CORS until it was made page-only on purpose;
  don't reopen it. The old `/:name` greeting route was removed because it
  answered 200 to every scanner probe.
- Routing is in JavaScript, not Rust, to stay under the free plan's 10 ms of
  CPU: most requests that miss `public/` are scanners, and answering them in
  wasm on a fresh isolate often went over. **Keep the wasm
  import and `initSync()` at the top level.** Startup CPU isn't counted
  against a request; loading it in `fetch()` would add it to a player's
  first puzzle. The README has
  the numbers and the query that counts requests over 10 ms.
- `src/lib.rs`: the wasm export, `puzzle_line(seed)`: the puzzle's 81
  characters, the solution's 81, then a digit for the level. **Keep web code out of it**: no requests,
  headers or JSON. `generate.rs` makes puzzles, `rate.rs` rates them, `bands.rs` is the solver and
  `board.rs` is the simpler board used for the random fill.
- `blood/`: the same five files in Blood, line for line. **Change both or
  neither**, then rebuild `blood/puzzle.wasm` (it's in git) and run
  `scripts/check-engines.mjs`. A seed must keep giving the same puzzle in both.
- `src/blood.js`: calls the Blood module. **The game must never depend on
  Blood**: `src/index.js` falls back to Rust if it can't load or fails.
- No `run_worker_first`: a browser tab opening `/api/puzzle` is answered
  with `404.html` by the asset layer and never reaches the Worker. That's
  wanted; it was briefly added so tabs got JSON, then reverted.
- `public/api-sample.html` (`/api-sample`): a saved `/api/puzzle` response
  shown as a page, styled like `404.html`, with what each field means. About
  ("Sample response"), Architecture, `llms.txt` and the README link it in
  place of the live API. It's a page, not a `.json` file, because a WAF rule
  on the `eswat2.app` zone answers every `*.json` path (and `.php`, `.env`)
  with a 403 before it reaches the Worker.
- `public/`: everything the site serves. `index.html` is the game, `about.html` is
  styled like the poker and retro apps' about pages, `architecture.html`
  explains how it's built, and `llms.txt` describes the site and API for LLMs.
- `public/v1.html` (`/v1`): the page as of `c45bf6a`, before our own generator,
  kept so it can be compared with the other sudokus. **It's frozen**: don't add
  features or restyle it. It differs only in its storage prefix
  (`proto-sudoku-v1::`, so it can't overwrite the main game's save), title and
  canonical link. It reads only `puzzle` and `ref` from `/api/puzzle`, so keep both.
- `docs/cloudflare-port.html`: the runbook from the port, kept as a record.
  A copy is published as a private claude.ai artifact; keep the two in step.
- `benches/puzzle.rs`: Criterion benchmarks for solve and a full puzzle
  (`cargo bench`), run natively.
- `tests/puzzles.rs`: checks puzzles with a separate, simple solver.
- `scripts/check-engines.mjs`: checks that both languages make the same puzzles, with the same levels.
- `scripts/check-seeds.mjs`: checks the seed text in `src/seed.js`.
- `scripts/build-id.sh`: works out the page's build id; `--stamp` writes it.
- `scripts/build-blood.sh`: rebuilds `blood/puzzle.wasm`; needs Blood 0.0.28.
- `scripts/deploy.sh`: the only way to deploy (see below).
- `scripts/update.sh`: the daily dependency update (see "Commands").
- `scripts/capture-about.mjs`: regenerates the About page screenshots from a
  running `npx wrangler@4 dev`. Usage is in its header.

## Commands

```
npx wrangler@4 dev                  # local, on :8787
bash scripts/deploy.sh --dry-run    # build and check, no upload
bash scripts/deploy.sh              # deploy to production
cargo bench                         # puzzle timings, natively
cargo test                          # is every puzzle sound?
node scripts/check-engines.mjs      # Rust and Blood agree (after a build)
bash scripts/update.sh --dry-run    # pending updates, changes nothing
bash scripts/update.sh              # cargo update, check, commit + push
```

`scripts/update.sh` has the same clean-`main` guard as `deploy.sh`. It treats
a changed `Cargo.lock` as the signal, runs the wasm build
(`wrangler deploy --dry-run`) and the native one (`cargo test`,
`cargo bench --no-run`), then commits `» cargo update` and pushes. It only
reports major-version bumps and never deploys. `--quiet` prints nothing when
there's nothing to do.

The build needs the wasm target (`rustup target add wasm32-unknown-unknown`).
`wrangler.jsonc` runs `wasm-pack build --release`; the first build installs wasm-pack.

## Deploying

- Wrangler runs through `npx wrangler@4` (scripts use `npx --yes wrangler@4`), which tracks
  the latest 4.x. Move to `@5` on purpose once it ships, after a `--dry-run`.
- **Pushing does not deploy.** Workers Builds was tried and dropped: with no
  Rust cache, each push took 6-7 minutes. Deploys are local and take about
  10-30 seconds.
- `scripts/deploy.sh` refuses unless you're on a clean `main` that matches
  `origin/main`, then tags the deploy with the commit
  (`wrangler deploy --message`). Commit and push first.
- A deploy is a production change. Ask before running it.
- **The Worker is named `proto-sudoku-cf`.** It was first deployed as
  `rust-sudoku-api` and renamed in the dashboard (Settings), which keeps its
  history and custom domain. Rename it the same way, and change `name` in
  `wrangler.jsonc` to match before the next deploy: a deploy under a name
  that doesn't exist creates a new Worker. The `workers.dev` address is off
  (`workers_dev: false`, `preview_urls: false`), as on the poker and retro
  apps.
- `sudoku.eswat2.app` is a Workers Custom Domain set in `wrangler.jsonc`.
  If it ever goes missing, `npx wrangler@4 triggers deploy` re-attaches it
  without redeploying code.

## Dependencies

- **No sudoku or random-number crates.** The solver is our own, and JavaScript
  passes in the seed, so the wasm needs only `wasm-bindgen`.
- **Keep `npx -p binaryen@134` in the build command.** It puts `wasm-opt` on
  the PATH. Without it wasm-pack downloads its own copy, and that failed
  every time (3 of 3, wasm-pack 0.15.2, 2026-12-26), though the same URL
  worked with curl.
- **A `wasm-bindgen` bump can make the next build slow.** The command-line
  tool must match the version in `Cargo.lock` exactly. wasm-pack handles
  that: when the installed one doesn't match it gets its own, which took
  about 2.5 minutes when it had to compile it.

## The API

- Keep the `/api/puzzle` JSON shape: `metrics.counts`, `puzzle`, `ref`, `tag`, `engine`,
  `seed`, `level`.
  The page and saved games depend on it. If it changes, regenerate
  the JSON in `public/api-sample.html` and the examples in `llms.txt` and the README.
- To call it locally: `curl -H 'Sec-Fetch-Site: same-origin' localhost:8787/api/puzzle`.
- `metrics.nanos` was removed on purpose. Workers freezes the clock while
  code runs, so timers read 0, and `std::time::Instant` panics in wasm.
  Timings live in `cargo bench`.
- `tag` is `"cloudflare"`. `engine` says which language made the puzzle.
- `level` is `easy`, `medium`, `hard` or `expert`: the hardest step a person
  needs. The README has the scale. **It must not change for a seed** once it's
  out, so a new technique in `rate.rs` needs a decision, not just a commit:
  it would move some expert puzzles to hard. Rating runs on every puzzle, so
  time it (`cargo bench`) after a change; it took about 17 µs natively.
- `seed` is text, 8 characters from `src/seed.js` (40 bits), because a 64-bit
  number would be rounded in JSON. **A seed must always give the same puzzle**:
  people have links to them. A change to the generator that alters its output
  breaks those links; `tests/puzzles.rs` fails if seed 42 (`0000001a`) changes.

## The page

- `public/index.html` is the whole game: one `<proto-sudoku>` custom element
  with Shadow DOM, plain CSS and an inline script. No build step, no
  dependencies, no CDN. Edit it directly. The file is about 7 KB compressed.
- **Quote one size: the gzipped page**, `gzip -9c public/index.html | wc -c`. Leave
  out headers, the favicon and anything the host adds, so it compares fairly
  with the other sudokus.
- It reproduces the Stencil component `proto-sudoku-wc` (MIT) that the page
  used to load from jsDelivr. **Keep it looking and behaving like that component**:
  - The look is Stencil's Tailwind classes written out as plain CSS. There's
    no CSS reset on purpose: buttons, the `hr` and the title start from
    browser defaults, as they did with Tailwind's preflight off.
  - Entries are only checked when you press Check ?, which erases wrong ones
    silently. A full board isn't solved until Check finds every cell right.
  - The keypad lists the digits no peer holds, worked out when the cell is
    selected and not refreshed after an entry.
  - Nothing is fetched until Rust or Blood is pressed.
  - The fetch matches ky's: a 10s timeout across all tries, and two retries
    (300ms, then 600ms) on a network error or a retryable status.
- **A fourth deliberate difference:** New Puzzle is one segmented button, Rust
  and Blood, with a grey "new puzzle" caption under it. Pressing either side
  makes a new puzzle with that language, and the filled side is the one that
  made the puzzle on the board. That comes from `engine` in the saved response,
  so there's no separate setting to keep in step. Neither side is filled on a
  first visit, after an error, or for games saved before this.
- The latest press wins: `refresh()` ignores a reply that a newer press has
  overtaken. The old board stays up, ignoring input, until the new one arrives;
  only after 300ms does it go blank and say "Loading...", which Stencil did at
  once. A failed load leaves the saved game alone, so a reload brings it back.
- Saved state keeps Stencil's keys and formats, so games carry over:
  `proto-sudoku::data` (the API response), `::inputs` (81 characters) and
  `::pick` (a cell index or `null`).
- **One deliberate difference:** every entry is saved as it's made, so a
  reload keeps unchecked entries. Stencil saved `::inputs` only on Check.
- **A second deliberate difference:** About, Architecture and eswat2.app links sit in
  the top-left corner, on the corner icon's row (`.links`, `#4e5964`). The row
  sits 3px below the icon's top (`top:.1875rem`), so the capitals and
  underline centre on the icon's ink (about 2-22px down its 24px box);
  centred line boxes looked dropped and top alignment looked high. Padding
  below keeps each link 24px tall. The underline is a light `#c5ccd3`, so it
  marks links on touch screens without weighing on the header; on hover the
  text and underline turn navy `#001f3f`, as the icon does. They use space the title's top margin already
  reserves, so they add no height: the page is 635px tall and still fits a phone without
  scrolling. Don't move them to a footer below the board: that pushes the
  game into scrolling.
- **A third deliberate difference:** with no puzzle (first visit, loading or a
  failed fetch) the board draws 81 blank cells, where Stencil left a bare
  rectangle. The welcome line shows only then, not during play. `.alerts`
  keeps a 32px `min-height` (one alert) so the page doesn't jump when it goes.
- **A fifth deliberate difference:** where Stencil showed its Tailwind version,
  the toolbar shows the puzzle's seed, `#k3f9x2ab`. Clicking it copies a link,
  `/?seed=k3f9x2ab`, which opens that puzzle. **A link opens in Rust unless it adds
  `&engine=blood`**, and copying a Blood puzzle's seed adds it. Both languages
  give the same board, so a link to the puzzle already on the board only
  switches language if nothing has been entered. If another game has entries in
  it, the page asks in a `<dialog>` before replacing it, and Escape keeps the
  game. The query goes once the link has been handled,
  so a reload keeps your game. Older saves have no seed and show none.
- **A sixth deliberate difference:** the puzzle's level sits under its seed
  (`.level`), in the height the "new puzzle" caption already uses. A box of four cells
  beside it fills up with the level, in greys, because the game's red, green and
  yellow already mean other things. Its hover text (a `title`) says what the
  level needs. The names and text are in `LEVELS` in `index.html`, and are quoted in the README,
  `architecture.html` and `llms.txt`: change them together. It's only a
  label: there's no way to ask for a level. Saves from before ratings have no
  level and show none.
- **A seventh deliberate difference:** the link to eswat2.dev in the top-right corner
  is the alien, where Stencil and v1 have the fingerprint. It's the icon the
  messages already use, so it costs almost nothing, where the fingerprint cost
  1 KB. It also shows at a glance that this isn't v1.
- **Comments in `index.html` ship to players**, and they were 1.5 KB of 9.4. Keep only
  the licence credit and short notes on what would surprise a reader; explain
  the rest here. Check the size with `gzip -9c public/index.html | wc -c`.
- The replace-game dialog is a `<form method="dialog">`: "Open it" sets
  `returnValue`, while "Keep my game" and Escape leave it empty. `onClick`
  ignores its buttons (`el.form`).
- Icons are `aria-hidden`; the link's label or the message beside them says it.
- Blood's filled half is a deep red (`#a4161a`), not the bright `#ff4136`, which
  already means delete and is too light behind white text.
- **After changing the inline script, run `bash scripts/build-id.sh --stamp`.**
  It writes the first 8 hex characters of the script's SHA-256 into
  `<meta name="build">` and the About page's footer. `scripts/deploy.sh`
  refuses a stale stamp. `scripts/build-id.sh <url>` prints what a server has.
- **Restart `npx wrangler@4 dev` after editing anything in `public/`.**
  Wrangler 4.161 serves the edited file but keeps the ETag it computed at
  startup, so a browser that already has the page gets `304 Not Modified`
  and keeps running the old copy, even on a normal reload. If the page's
  `<meta name="build">` doesn't match `bash scripts/build-id.sh`, this is why. Deploys
  aren't affected: assets are hashed again on upload.
- Cells keep Stencil's `cell-<n>` class; `scripts/capture-about.mjs` uses it.
- It fetches the relative `/api/puzzle`, so the page works on any hostname
  that serves it.

## Licence

- The repo is **MIT**. It was AGPL-3.0-or-later up to `c45bf6a`, while the
  Worker linked the AGPL `sudoku` crate. Don't add that crate back, even for
  tests or benchmarks, and don't copy code from it.
- New dependencies must be MIT-compatible (MIT, Apache-2.0, BSD and the like).
- The "Source (MIT)" links in the page footers and the "Source" section of
  `llms.txt` point at this repo.
- `public/index.html` adapts the author's own MIT-licensed code, including
  `proto-sudoku-wc`, and credits it in its header comment. Keep that credit.

## Keeping the copy true

- The About page, `architecture.html`, `llms.txt` and the README describe the
  same facts (routes, response shape, hostnames, deploys). A change to one
  usually means updating the others.
- `eswat2.app` lists this app in its own `llms.txt` and app cards. If the
  description or URLs change, update that site too.
