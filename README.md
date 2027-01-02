# proto-sudoku-cf

a sudoku game on Cloudflare Workers, with its own puzzle generator and solver: written in [Rust][rust], then again in [Blood][blood], both compiled to WebAssembly behind a small JavaScript router. one button with two halves makes a new puzzle, and shows which language made the one on the board...

- [sudoku.eswat2.app][app] -- _the page, a single-file vanilla web component (no build, no dependencies)_
- [sudoku.eswat2.app/api-sample][app-sample] -- _a sample api response (the api itself answers only the page)_

## dependencies:

[![wasm-bindgen][badge-wasm-bindgen]][wasm-bindgen]
[![criterion][badge-criterion]][criterion]

## usage:

`npx wrangler@4 dev`

- [localhost:8787][local]
- [localhost:8787/api-sample][sample]

to deploy (builds locally, then uploads):

```
bash scripts/deploy.sh
```

the script only deploys a clean `main` that matches `origin/main`, and tags the deploy with the commit (`wrangler deploy --message`). `bash scripts/deploy.sh --dry-run` builds and checks without uploading.

the first build installs [wasm-pack][wasm-pack] and needs the wasm target (`rustup target add wasm32-unknown-unknown`). `wasm-opt` comes from the `binaryen` npm package, because wasm-pack's own download of it failed. the first build after a `wasm-bindgen` update can take a few minutes while wasm-pack gets the matching version.

> there is no auto-deploy: Cloudflare Workers Builds was tried, but with no Rust cache it took 6-7 minutes per push. Local deploys take about 10-30 seconds (the first scripted deploy took 9 seconds).

a deploy publishes to one hostname, **sudoku.eswat2.app**: a Workers Custom Domain, set in `wrangler.jsonc` (`routes` with `custom_domain: true`). Cloudflare manages its DNS record and certificate, and every `wrangler deploy` re-applies it. A brand-new custom domain can take a few minutes before DNS answers. the workers.dev address and Preview URLs are off (`"workers_dev": false`, `"preview_urls": false`).

the page calls the api with the relative path `/api/puzzle`, so it works on any hostname that serves it.

to check which commit is live:

```
npx wrangler@4 deployments list
```

if a custom domain ever goes missing (for example after a deploy made with a token that can't edit the `eswat2.app` zone), re-attach it without redeploying code:

```
npx wrangler@4 triggers deploy
```

## routes:

| Route | Description |
| :--- | :--- |
| `/` | _`public/index.html`, served by Workers Static Assets_ |
| `/v1` | _`public/v1.html`, the game before our own generator, kept to compare (see [v1 and v2](#v1-and-v2))_ |
| `/about` | _`public/about.html`, styled like the poker and retro about pages. `node scripts/capture-about.mjs` regenerates its screenshots in `public/images/`_ |
| `/architecture` | _`public/architecture.html`, styled like the poker and retro architecture pages_ |
| `/llms.txt` | _`public/llms.txt`, notes for AI clients_ |
| `/favicon.svg`, `/favicon.ico` | _the icon; the `.ico` is a 32px render of the svg_ |
| `/api-sample` | _`public/api-sample.html`, a saved `/api/puzzle` response with what each field means_ |
| `/api/puzzle` | _a new puzzle and its solution, for the page only: other callers get the 404 page. `?engine=blood` asks the Blood version; anything else gets Rust. `?seed=k3f9x2ab` asks for that puzzle; text that isn't a seed gets a 400_ |
| any other path | _404, with `public/404.html` as the body, `no-store` and `noindex`_ |

static files win over the Worker: any path matching a file in `public/` never runs the Worker. for the rest, `src/index.js` does the routing and builds the JSON in plain JavaScript, and only a puzzle request runs the wasm, which returns the puzzle and its solution as one string. methods other than `GET` and `HEAD` get 405.

the routing used to be in Rust too. it moved on 2026-12-23 because most requests that miss `public/` are scanners, and answering those in wasm on a freshly started Worker often passed the free plan's 10 ms of CPU: in 30 days, 38 of the 41 requests over it were 404s. it also halved the wasm, from 535 KB to 264 KB. requests over the limit fell from 11.4% (34 of 299, the 7 days before) to 0.6% (1 of 170, the 3 days after). dropping the `worker`, `serde_json` and `base64` crates and building with wasm-pack instead of worker-build then took the wasm to 76 KB, and replacing the `sudoku` crate with our own solver took it to 29 KB. rating puzzles brought it to 37 KB. to count requests over the limit:

```
cf sql query "SELECT httpResponseStatus, COUNT(*) AS n FROM events.workersInvocations WHERE timestamp >= NOW() - INTERVAL '3' DAY AND scriptName = 'proto-sudoku-cf' AND cpuTimeUs > 10000 GROUP BY httpResponseStatus LIMIT 10"
```

`/api/puzzle` answers only a same-origin `fetch()` from the page, which browsers mark with `Sec-Fetch-Site: same-origin` (older browsers fall back to a same-host `Referer`). a browser tab, another site or plain `curl` gets the 404 page, and there are no CORS headers. headers can be forged, so this keeps casual callers out; it is not authentication. to try it locally:

```
curl -s -H 'Sec-Fetch-Site: same-origin' localhost:8787/api/puzzle
```

## the generator:

one algorithm, two languages, and no sudoku library. the files match one to one:

| Rust | Blood | What it does |
| :--- | :--- | :--- |
| `src/generate.rs` | `blood/generate.blood` | _makes a puzzle from a numeric seed: fill a board at random, then remove clues in symmetric pairs while one solution remains_ |
| `src/bands.rs` | `blood/bands.blood` | _the solver: a 27-bit mask per digit for every three rows, and a table of the six patterns a digit can follow in them_ |
| `src/board.rs` | `blood/board.blood` | _a simpler board, used for the random fill_ |
| `src/rate.rs` | `blood/rate.blood` | _rates it: solves it the way a person would and notes the hardest step_ |
| `src/lib.rs` | `blood/export.blood` | _`puzzle_line(seed)`, the one function JavaScript calls_ |

the same seed gives the same puzzle in both. to check that, and the puzzles themselves:

```
cargo test                       # against a separate, much simpler solver
node scripts/check-engines.mjs   # rust and blood agree on 10,000 puzzles and levels (after a build)
node scripts/check-seeds.mjs     # the 8-character seeds are valid and don't collide
```

wasm, timed in Node on an M1, including the string but not the JSON:

| | Size | First puzzle | Each one after |
| :--- | ---: | ---: | ---: |
| with the `sudoku` crate, before | 75.6 KB | 1.6 ms | 0.13 ms |
| Rust | 36.6 KB | 0.8 ms | 0.11 ms |
| Blood | 28.5 KB | 0.6 ms | 0.11 ms |

## levels:

there's no standard scale for sudoku, so this one is ours. the rating takes the easiest step there is, over and over, and the hardest one it needed sets the level. the mix is from 10,000 puzzles:

| Level | Needs | Share |
| :--- | :--- | ---: |
| `easy` | _singles only_ | 67% |
| `medium` | _locked digits, pairs or triples_ | 10% |
| `hard` | _an X-Wing, a Swordfish, an XY-Wing or a quad_ | 4% |
| `expert` | _something beyond those, which the rating doesn't look for_ | 19% |

the number of clues says little about it: the average is about 27 at every level.

### what the game shows

the level sits under the seed: a box of four cells, then the name. hovering over either one shows what the level needs:

| Level | Box | Hover text |
| :--- | :--- | :--- |
| Easy | _1 of 4 filled_ | "Singles are enough" |
| Medium | _2 of 4_ | "Needs pairs, triples or locked digits" |
| Hard | _3 of 4_ | "Needs an X-Wing, XY-Wing, Swordfish or quad" |
| Expert | _4 of 4_ | "Needs more than an X-Wing, XY-Wing or Swordfish" |

- the names and hover text are in `LEVELS` in `public/index.html`. the engines only return a digit, 0 to 3, and `src/index.js` turns it into the word in the response. so the text is the same whichever language made the puzzle.
- expert's text doesn't mention quads, but the rating tries them too before it gives up.
- it's a plain `title`, so it needs a mouse: a phone shows only the box and the name. the About page explains the levels for everyone.
- a game saved before levels existed shows no level.

### the steps it knows

a _unit_ is a row, a column or a box. two cells _see_ each other if they share one. every step but the singles only rules digits out, which is what uncovers the next single.

| Level | Step | What it is | In `rate.rs` |
| :--- | :--- | :--- | :--- |
| `easy` | naked single | _a cell with one digit left_ | `fill_singles` (`board.rs`) |
| `easy` | hidden single | _a digit with one place left in a unit_ | `fill_singles` (`board.rs`) |
| `medium` | locked digits | _a digit's places in one unit all lie in another unit too, so it can't be anywhere else in that one. for example, in a box they all fall in one row_ | `locked` |
| `medium` | naked pair or triple | _two cells in a unit with only two digits between them, or three with three: no other cell in the unit can have those digits_ | `subsets` |
| `medium` | hidden pair or triple | _two digits with only two places between them in a unit, or three with three: those cells can't hold anything else_ | `subsets` |
| `hard` | X-Wing | _in two rows, a digit fits only the same two columns, so it can't be anywhere else in those columns. or columns and rows the other way round_ | `fish` |
| `hard` | Swordfish | _an X-Wing with three rows and three columns_ | `fish` |
| `hard` | XY-Wing | _a cell with digits x and y sees one with x and z and one with y and z. one of those two must be z, so no cell that sees both can be_ | `wings` |
| `hard` | naked or hidden quad | _the same as a pair or triple, with four cells and four digits_ | `subsets` |

the Blood functions have the same names, in `blood/rate.blood` and `blood/board.blood`. anything else makes a puzzle `expert`: longer chains, colouring, bigger fish, or a guess.

### cost

rating adds about 0.02 ms to a puzzle, and 0.2 ms to the first one after the Worker starts. it makes no extra requests, and the free plan's limit is 10 ms a request.

### how it works

this is `rate()` in `src/rate.rs`, and the same in `blood/rate.blood`:

1. fill in singles until there are none left. if the board is full, stop: the level is the hardest one reached so far.
2. try every medium step. if any of them rules a digit out, go back to 1.
3. only if none did, try every hard step. if one helps, go back to 1.
4. if nothing helps, stop: it's `expert`.

### what the level does and doesn't say

- it's the hardest _kind_ of step, not how many there are or how long the puzzle takes. one X-Wing makes a puzzle `hard`, however easy the rest is.
- `expert` means the rating ran out of steps, so it covers everything from slightly past an XY-Wing to very hard.
- it never changes the puzzle, and a seed always has the same level, in Rust and in Blood. teaching the rating a new step would move some `expert` puzzles down, so that's a decision, not a tidy-up.
- it's only a label: you can't ask for a level.

### how it's checked

- `tests/puzzles.rs` has a known puzzle for each level, plus "AI Escargot", a famously hard one that has to come out `expert`. it also checks that turning a puzzle on its side, swapping its bands and renaming its digits doesn't change the level, on 2,000 puzzles.
- `scripts/check-engines.mjs` checks that Rust and Blood give the same level, on 10,000 puzzles.

## v1 and v2:

v1 is the single-file page before we wrote our own generator, from 2026-11-12 to late December, with the `sudoku` crate making the puzzles. its [last version][v1] is the one measured here. v2 is what has run since 2026-12-31; levels came a day later.

v1 is also the one to compare with [the other ten sudokus][ten]: it's the same game as theirs. v2 does things none of them do, so its size isn't a fair match.

v1 is still playable at [`/v1`](https://sudoku.eswat2.app/v1). it's that last version with two changes: its own saved-game keys (`proto-sudoku-v1::`), so the two games don't overwrite each other, and a title and canonical link. its puzzles now come from our Rust generator, because the crate is gone.

[v1]: https://github.com/eswat2/proto-sudoku-cf/tree/c45bf6a
[ten]: https://mcp.eswat2.app/ten-sudokus

| | v1 | v2 |
| :--- | :--- | :--- |
| page, gzipped | 7.0 KB | 7.0 KB (9.4 KB at first) |
| puzzles made by | _the `sudoku` crate_ | _our own generator, in Rust and in Blood_ |
| wasm, on the server | 75.6 KB | 36.6 KB Rust + 28.5 KB Blood |
| each puzzle, in wasm | 0.13 ms | 0.11 ms, rating included |
| new puzzle | _one button_ | _Rust or Blood, and the filled half made the board_ |
| seed and share link | _no_ | `/?seed=k3f9x2ab` |
| level | _no_ | _easy, medium, hard or expert_ |
| corner icon | _fingerprint_ | _the alien_ |
| a link over a game in progress | _no links_ | _asks first_ |
| "Loading..." | _at once_ | _only after 300 ms_ |
| license | AGPL-3.0-or-later | MIT |

the wasm figures for v1 are from its last build, 2026-12-26. v2 first came out 2.4 KB bigger than v1, gzipped: seeds and links 0.8 KB, the Rust and Blood button 0.6 KB, the level 0.5 KB, the dialog 0.3 KB and the later "Loading..." 0.1 KB. the board, the keypad, Check and the saved-game keys are the same in both.

on 2027-01-02 it came back down to v1's size with nothing removed from the game:

- **comments**, over a kilobyte. a page with no build step ships its comments, so the ones that only explained the code moved to `CLAUDE.md`. v1 still has all of its own, about 1 KB.
- **the corner icon**, about a kilobyte. the fingerprint traced the outline of every ridge. v2 reuses the alien it already shows beside messages, which also tells the two apart.
- **code**, about 0.1 KB. gzip had already squeezed out most of the repetition, so tidying saved little.

Blood is pre-alpha, so the site doesn't depend on it: if the Blood module can't load or fails, Rust makes the puzzle. the compiled module, `blood/puzzle.wasm`, is in git, so building the site doesn't need the Blood compiler. to rebuild it, with Blood 0.0.28:

```
BLOOD=/path/to/blood bash scripts/build-blood.sh
```

## output:

```
{
  "metrics": {
    "counts": {
      "blanks": 54,
      "clues": 27
    }
  },
  "puzzle": ".7...3.....196...49.84.....8.7...3..1...3...8..4...7.9.....81.22...476.....3...4.",
  "ref": "NDcyMTgzNTk2NTMxOTYyODc0OTY4NDc1MjMxODk3MjE0MzY1MTU2NzM5NDI4MzI0ODU2NzE5NzQzNjk4MTUyMjE5NTQ3NjgzNjg1MzIxOTQ3",
  "tag": "cloudflare",
  "engine": "rust",
  "seed": "k3f9x2ab",
  "level": "easy"
}
```

| Property | Description |
| ---: | :--- |
| **metrics** | _insight into the puzzle counts_ |
| **puzzle** | _a string representing the puzzle board (dots are blank cells)_ |
| **ref** | _the base64 encoded solution to the puzzle_ |
| **tag** | _the platform serving the api_ |
| **engine** | _the language that made the puzzle: `rust` or `blood`_ |
| **seed** | _the puzzle's number: 8 characters, digits and lower-case letters without i, l, o and u (`src/seed.js`). the same seed always gives the same puzzle, so `/?seed=k3f9x2ab` is a link to it. the link opens in Rust unless it adds `&engine=blood`_ |
| **level** | _how hard it is: `easy`, `medium`, `hard` or `expert` (see [levels](#levels))_ |

> `metrics.nanos` was dropped in the Workers port: Workers freezes the clock while code runs, so timings always read 0. Use `cargo bench` instead.

## benchmarks:

```
cargo bench
```

times `solve`, `rate` and `puzzle_line` (the whole job) natively with [criterion][criterion] (`benches/puzzle.rs`). on an M1 they take about 1.7 µs, 17 µs and 78 µs. native is about 1.5x faster than the wasm build Workers runs.

## developer notes:

the game is `public/index.html`: one `<proto-sudoku>` custom element with Shadow DOM, plain CSS and an inline script; the file is about 7 KB compressed. there's nothing to build or bump: edit the file, then restart `npx wrangler@4 dev` (it keeps stale ETags for edited files, so a browser can keep the old page). after changing the script, run `bash scripts/build-id.sh --stamp`: it writes a short hash of the page's code into `<meta name="build">` and the About page's footer, and `scripts/deploy.sh` refuses a stale one. `bash scripts/build-id.sh [url]` prints the id for the file or any server. it reproduces the look and behaviour of the [proto-sudoku-wc][proto-sudoku-wc] Stencil component the page used to load from jsDelivr (about 40 KB), down to its saved-game keys, so games in progress carry over.

to check for updates (changes nothing):

```
bash scripts/update.sh --dry-run
```

to update packages:

```
bash scripts/update.sh
```

this runs `cargo update`. if `Cargo.lock` changed, it checks the wasm build (`wrangler deploy --dry-run`) and the native one (`cargo test`, `cargo bench --no-run`), then commits `» cargo update` and pushes. it doesn't deploy, so run `bash scripts/deploy.sh` afterwards. it lists major-version bumps but doesn't apply them, because they need a `Cargo.toml` change. `--quiet` prints nothing when there's nothing to do, for a daily runner.

## references:

- [wasm-pack][wasm-pack] - _builds the Rust code to WebAssembly_
- [cargo-outdated][out-dated] - _new cargo subcommand_
- [cargo-update][up-date] - _update dependencies_
- [docs/cloudflare-port.html](docs/cloudflare-port.html) - _the runbook for the Actix → Workers port_

## status:

Heroku's free tier ended in November 2022, and the Actix version of this repo became local-only. In November 2026 it was ported to Cloudflare Workers.

The serverless version on Vercel is still running...

- [puzzle][puzzle-io] -- _vercel_

## license:

This repo is licensed under [MIT](LICENSE). It was written with Claude Code.

Up to commit `c45bf6a` it was AGPL-3.0-or-later, because the puzzles came from
the [sudoku][sudoku] crate, which is AGPL-3.0. The generator and solver are now
our own and use none of that crate's code. Copies of the earlier versions keep
their AGPL terms. The fonts in `public/fonts/` are under the SIL Open Font
License, included there.

The game UI in `public/index.html` adapts the author's own MIT-licensed code,
including [proto-sudoku-wc][proto-sudoku-wc], and credits it in its header. The
older local Actix version, [eswat2/rust-sudoku-api][rust-sudoku-api], still uses
the crate and stays under AGPL-3.0-or-later.


[app]: https://sudoku.eswat2.app
[app-sample]: https://sudoku.eswat2.app/api-sample
[proto-sudoku-wc]: https://www.npmjs.com/package/proto-sudoku-wc
[wasm-pack]: https://crates.io/crates/wasm-pack
[wasm-bindgen]: https://crates.io/crates/wasm-bindgen
[sudoku]: https://crates.io/crates/sudoku
[blood]: https://blood-lang.org
[rust]: https://rust-lang.org
[about]: https://sudoku.eswat2.app/about
[rust-sudoku-api]: https://github.com/eswat2/rust-sudoku-api
[criterion]: https://crates.io/crates/criterion
[local]: http://localhost:8787
[sample]: http://localhost:8787/api-sample
[puzzle-io]: https://sudoku-rust-api.vercel.app/api/puzzle

[out-dated]: https://github.com/kbknapp/cargo-outdated
[up-date]: https://doc.rust-lang.org/cargo/commands/cargo-update.html

[badge-wasm-bindgen]: https://img.shields.io/badge/crates.io-wasm--bindgen-orange
[badge-criterion]: https://img.shields.io/badge/crates.io-criterion-orange
