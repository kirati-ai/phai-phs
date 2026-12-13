#!/bin/sh
# Exports the website to html/ with the manual under html/manual/ (run from website/, phs in PATH or
# ../target/debug/phs). The manual is exported first (manual/html), then copied into public/manual.
set -eu
cd "$(dirname "$0")"
PHS=${PHS:-../target/debug/phs}
(cd ../manual && "$PHS" export)
rm -rf public/manual && cp -r ../manual/html public/manual
"$PHS" export
echo "website: html/ ready (open html/index.html, or copy html/ to the web server's folder)"
