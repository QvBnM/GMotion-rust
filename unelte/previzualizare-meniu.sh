#!/usr/bin/env bash
# Previzualizarea din meniu: randeaza ecranul de comparare intr-un PNG si il
# pune in `rust/fereastra/imagini/`, de unde il ia `meniu.slint`.
#
# Slint nu poate desena o componenta la scara intr-un dreptunghi, iar
# aplicatia nu poate porni a doua platforma ca sa randeze singura ecranul
# (`MinimalSoftwareWindow` cere `set_platform`, care se cheama o data).
# Deci imaginea se face aici, din ACELASI editor, si se commiteaza.
#
# **Se regenereaza cand se schimba editorul**, in acelasi commit: altfel
# meniul arata un ecran care nu mai exista. Asta e exact capcana de care
# vorbeste decizia din JURNAL.md, 2026-12-04.
set -euo pipefail
cd "$(dirname "$0")/.."

IESIRE=rust/fereastra/imagini/previzualizare-comparare.png
mkdir -p "$(dirname "$IESIRE")"

(cd rust && cargo run --release -p gmotion-fereastra --example captura -- \
    ../referinta/instantanee/testsimilitudine.json \
    CharismaERP_GetsBet CharismaERP_GetsBet_Copy \
    dbo.TESTSIMILITUDINE_AnalizaVanzari \
    "../$IESIRE" --tema intunecat)

echo "scris $IESIRE"
