#!/usr/bin/env bash
# Fotografiaza fiecare ecran al aplicatiei la mai multe marimi de fereastra si
# face din ele o foaie, ca sa se vada dintr-o privire ce iese din fereastra
# (etapa 44). Se strica astfel: un ecran care nu incape la o marime, sau o
# captura care nu aseaza bara dupa regula aplicatiei.
#
#   unelte/capturi-marimi.sh <director> [900x560 1024x768 ...]
set -euo pipefail
cd "$(dirname "$0")/.."
OUT=${1:?director de iesire}
shift || true
MARIMI=("$@")
[[ ${#MARIMI[@]} -gt 0 ]] || MARIMI=(900x560 1024x768 1280x720 1440x900 1920x1080 2560x1440)
INST=referinta/instantanee/previzualizare.json
REF=CharismaERP_Referinta
BAZA=CharismaERP_Client1
( cd rust && cargo build --release -q -p gmotion-app --examples )
EX=rust/target/release/examples
mkdir -p "$OUT"
for m in "${MARIMI[@]}"; do
  w=${m%x*}; h=${m#*x}; d="$OUT/$m"; mkdir -p "$d"
  echo "== $m"
  "$EX/captura_intrare" "$d" --latime "$w" --inaltime "$h" --t 5.6,13.4 >/dev/null
  "$EX/captura_lista" "$INST" "$REF" "$BAZA" "$d/lista.png" --latime "$w" --inaltime "$h" >/dev/null
  "$EX/captura_detalii" "$INST" "$REF" "$BAZA" "$d/lista-inchis.png" "$d/detalii.png" "$d/detalii-lat.png" --latime "$w" --inaltime "$h" >/dev/null
  "$EX/captura_flux" "$INST" "$REF" "$BAZA" "$d/flux-lista.png" "$d/editor.png" --latime "$w" --inaltime "$h" >/dev/null
  "$EX/captura_deploy" "$INST" "$REF" "$BAZA" "$d/deploy.png" --latime "$w" --inaltime "$h" >/dev/null
  "$EX/captura_kit" rust/core/tests/date/deploy_uspD406_ComputeData_AssetData.sql "$d/kit.png" --latime "$w" --inaltime "$h" >/dev/null
done
python3 -I unelte/foaie-marimi.py "$OUT" "${MARIMI[@]}"
