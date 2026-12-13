#!/bin/sh
# Exports the website, its manual under /manual included, to html/ (run from website/, phs in PATH or
# ../target/debug/phs). Open html/index.html, or copy html/ to the web server's folder.
set -eu
cd "$(dirname "$0")"
PHS=${PHS:-../target/debug/phs}
"$PHS" export
echo "website: html/ ready (open html/index.html, or copy html/ to the web server's folder)"
