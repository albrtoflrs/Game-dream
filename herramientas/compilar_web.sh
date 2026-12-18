#!/usr/bin/env bash
# Compila la versión web (móvil) del juego en web/dist.
# Requisitos: rustup target add wasm32-unknown-unknown
#             cargo install wasm-bindgen-cli --version 0.2.130
#             wasm-opt reciente (binaryen 120 o superior; las versiones antiguas rompen el .wasm).
#             Se puede indicar con WASM_OPT=/ruta/a/wasm-opt
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --profile web --target wasm32-unknown-unknown
rm -rf web/dist && mkdir -p web/dist
wasm-bindgen --target web --no-typescript --out-dir web/dist --out-name game_dream \
  target/wasm32-unknown-unknown/web/game_dream.wasm
"${WASM_OPT:-wasm-opt}" -Oz --strip-debug --strip-producers \
  --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
  --enable-mutable-globals --enable-reference-types --enable-multivalue \
  -o web/dist/game_dream_bg.wasm web/dist/game_dream_bg.wasm
# Copia comprimida: el navegador la descomprime al vuelo (descarga ~3 veces menor).
gzip -9 -k -c web/dist/game_dream_bg.wasm > web/dist/game_dream_bg.wasm.gz
cp web/index.html web/dist/
# Carga por partes: cada modelo 3D se sirve aparte, como web/dist/datos/<ruta>.glb.json
# (una cadena JSON con el binario en base64; el servidor del artefacto no sirve .glb).
(cd assets && find modelos -name '*.glb') | while read -r modelo; do
  mkdir -p "web/dist/datos/$(dirname "$modelo")"
  { printf '"'; base64 -w0 "assets/$modelo"; printf '"'; } > "web/dist/datos/$modelo.json"
done
du -sh web/dist/datos
ls -la web/dist
