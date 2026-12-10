#!/usr/bin/env bash
set -e
SRC=../frontend/css
DST=frontend/static/css
mkdir -p "$DST"
cp "$SRC"/*.css "$DST"/

echo "Copied CSS to $DST"
