#!/bin/bash
# The game's build id: the first 8 hex characters of a SHA-256 of the inline
# <script> in public/index.html. It's stamped into that page's
# <meta name="build"> and the About page's footer. Usage:
#
#   bash scripts/build-id.sh                            # public/index.html
#   bash scripts/build-id.sh https://sudoku.eswat2.app/ # what a server serves
#   bash scripts/build-id.sh --stamp                    # write it into both pages
#   bash scripts/build-id.sh --check                    # fail if a stamp is stale
#
# It's worked out from the script, not read from the stamp, and it warns if
# the page's own stamp says something else.
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"

python3 -I - "${1:-public/index.html}" <<'PY'
import hashlib, re, subprocess, sys
arg = sys.argv[1]
META = r'(<meta name="build" content=")([0-9a-f]*)(")'
FOOT = r'(<span class="build">build )([0-9a-f]*)(</span>)'
PAGES = [("public/index.html", META), ("public/about.html", FOOT)]

def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()

if arg.startswith("http"):
    html = subprocess.run(["curl", "-fsS", arg], check=True, capture_output=True).stdout.decode()
else:
    html = read("public/index.html" if arg.startswith("--") else arg)
start = html.rindex("<script>") + len("<script>")
build = hashlib.sha256(html[start:html.index("</script>", start)].encode()).hexdigest()[:8]

if arg in ("--stamp", "--check"):
    for path, pattern in PAGES:
        text = read(path)
        found = re.findall(pattern, text)
        if len(found) != 1:
            sys.exit(f"{path}: expected one build stamp, found {len(found)}")
        if arg == "--check" and found[0][1] != build:
            sys.exit(f"{path}: stamped {found[0][1] or 'nothing'}, but the code is {build} (run scripts/build-id.sh --stamp)")
        if arg == "--stamp":
            with open(path, "w", encoding="utf-8") as f:
                f.write(re.sub(pattern, rf"\g<1>{build}\g<3>", text))
else:
    stamp = re.search(META, html)
    if stamp and stamp[2] != build:
        print(f"warning: the page is stamped {stamp[2]}", file=sys.stderr)
print(build)
PY
