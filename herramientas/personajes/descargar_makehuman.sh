#!/usr/bin/env bash
# Descarga los recursos de MakeHuman (CC0) que usa construir_personajes.py.
# Uso: herramientas/personajes/descargar_makehuman.sh <carpeta_destino>
set -euo pipefail
DEST="${1:?indica la carpeta de destino}"
mkdir -p "$DEST"
B=https://raw.githubusercontent.com/makehumancommunity/makehuman/master/makehuman/data
for p in 3dobjs/base.obj rigs/default.mhskel rigs/default_weights.mhw \
  targets/macrodetails/caucasian-male-young.target \
  targets/macrodetails/caucasian-male-old.target \
  targets/macrodetails/universal-male-young-minmuscle-minweight.target \
  targets/macrodetails/height/male-young-averagemuscle-minweight-maxheight.target; do
  curl -sfL "$B/$p" -o "$DEST/$(basename "$p")"
done
echo "Recursos de MakeHuman en $DEST"
