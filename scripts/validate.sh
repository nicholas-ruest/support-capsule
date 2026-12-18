#!/usr/bin/env bash
set -euo pipefail

echo "[support-capsule] rust format"
cargo fmt --all -- --check
echo "[support-capsule] strict clippy"
cargo clippy --workspace --all-targets --all-features -- -D warnings
echo "[support-capsule] tests"
cargo test --workspace --all-features
echo "[support-capsule] release"
cargo build --workspace --all-features --release
echo "[support-capsule] docs"
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
echo "[support-capsule] package inventory"
cargo package --workspace --allow-dirty --list >/dev/null
echo "[support-capsule] forbidden unsafe"
if rg -n 'unsafe[[:space:]]*\{' crates --glob '*.rs'; then
  echo "unsafe block found" >&2
  exit 1
fi
echo "[support-capsule] RustSec"
cargo audit --deny warnings
echo "[support-capsule] held-out benchmark"
cargo run --quiet -p capsule-benchmark
echo "[support-capsule] fresh WASM contract"
rm -rf pkg
wasm-pack build crates/capsule-wasm --target web --out-dir ../../pkg --release
echo "[support-capsule] frozen frontend"
npm ci --ignore-scripts
npm run typecheck
npm run lint
npm test
npm run build
npm audit --omit=dev
echo "[support-capsule] inventories"
test "$(find crates -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')" -ge 24
test "$(find docs/adrs -name 'ADR-*.md' | wc -l | tr -d ' ')" -eq 25
rg -q '"qualifying_count": 23' inventories/crates.json
rg -q '"qualifying_count": 25' inventories/adrs.json
rg -q '"qualifying_count": 10' inventories/contexts.json
echo "[support-capsule] animated SVGs"
test "$(find docs/assets -name '*.svg' | wc -l | tr -d ' ')" -eq 4
for svg in docs/assets/*.svg; do
  xmllint --noout "$svg"
  rg -q '<animate(Motion)? ' "$svg"
  rg -q '<title ' "$svg"
  rg -q '<desc ' "$svg"
done
test -s docs/assets/desktop.png
test -s docs/assets/mobile.png
echo "[support-capsule] browser journeys"
npm run e2e
echo "[support-capsule] language inventory"
rust_lines="$(find crates -name '*.rs' -print0 | xargs -0 wc -l | tail -1 | awk '{print $1}')"
ts_lines="$(find src tests -name '*.ts' -print0 | xargs -0 wc -l | tail -1 | awk '{print $1}')"
js_lines="$(find src tests -name '*.js' -print | wc -l | tr -d ' ')"
printf 'Rust=%s TypeScript=%s handwritten_runtime_JavaScript_files=%s\n' "$rust_lines" "$ts_lines" "$js_lines"
test "$rust_lines" -gt "$ts_lines"
test "$js_lines" -eq 0
echo "[support-capsule] PASS"
