#!/usr/bin/env bash
# Regenerates src-xiao/src/proto.rs from the mobius protos in src-xiao/proto/.
#
#   regen-protos.sh                        # regenerate from src-xiao/proto
#   regen-protos.sh --proto /path/to/proto # copy the protos from a mobius checkout first
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
protos="$root/src-xiao/proto"
out="$root/src-xiao/src/proto.rs"
plugin_version="0.5.0"
source=""

while [ $# -gt 0 ]; do
  case "$1" in
    --proto) source="$2"; shift 2 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done

command -v protoc >/dev/null || { echo "protoc is not installed" >&2; exit 1; }
if [ -n "$source" ]; then cp "$source"/*.proto "$protos"/; fi

grep -qs "\"protoc-gen-prost $plugin_version " "$root/.xiao/.crates.toml" || cargo install --quiet --locked --force --root "$root/.xiao" "protoc-gen-prost@$plugin_version"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
protoc --plugin=protoc-gen-prost="$root/.xiao/bin/protoc-gen-prost" --prost_out="$tmp" \
       --prost_opt='type_attribute=.=#[derive(serde::Serialize)]' \
       --proto_path="$protos" "$protos"/*.proto
mv "$tmp/_" "$out"
rustfmt +nightly --edition 2024 "$out"
echo "wrote $out ($(wc -l < "$out") lines)"
