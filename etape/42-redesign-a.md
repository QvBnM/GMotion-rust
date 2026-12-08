# Etapa 42 — Redesign-ul A, ecran cu ecran (2026-12-08)

**Stare:** AMANATA
**Amanata:** asteapta „da"-ul lui Mihai pe lista; lucrul s-a mutat pe logo-ul D (etapa 43). Se reporneste cu raspunsul pe perechile lista / macheta.
**Branch:** claude/clever-cerf-hjk2qh
**Deschisa:** 2026-12-08 · **Incheiata:** —

## Scop

Cele patru ecrane principale (lista, conectarea, editorul, deploy-ul) arata ca
machetele A alese de Mihai pe 2026-12-08. Machetele sunt in afara repo-ului
(artefacte), facute din capturile de acum si din paleta `jetoane.rs`; ce s-a
ales e scris mai jos, ca sa nu depinda nimic de ele. Se face pe rand, incepand
cu lista.

## Criterii de terminare

Pentru fiecare ecran: captura la aceeasi rezolutie langa macheta si „da"-ul lui
Mihai pe pereche (CLAUDE.md, sectiunea 10). Functiile raman toate; se muta, nu
se scot.

**Lista (macheta A)**

- [ ] randul 1: starile ca file cu numarul in ele, fila activa subliniata;
      progresul intr-un singur loc (inel + „1/8 revizuite · 0 in plan");
      Deploy (N) singurul buton albastru, dreapta sus.
- [ ] randul 2: cautarea (Ctrl F), baza (doar cu mai multe baze), tipurile,
      butonul „Filtre" cu numarul filtrelor active, pastilele filtrelor
      active cu ×, apoi la dreapta Harta (Ctrl H), Recompara si „...".
- [ ] panoul „Filtre": stare, impact, operatie, creat, modificat, similar,
      resetarea si „N din M obiecte"; fara filtre active butonul e simplu.
- [ ] meniul „...": toate vizibilele in plan (cu / fara cele deja
      deployate), Export CSV, Ajutor F1, Deconecteaza.
- [ ] Recompara care ruleaza se inlocuieste pe loc cu textul, numarul,
      bara si Opreste, pe randul 2.
- [ ] Deschide / + apar pe randul selectat sau sub mouse, nu pe fiecare rand.
- [ ] la 1366: cautarea 260 px, Harta fara „Ctrl H"; la 1024: bara laterala
      stransa singura (regula de la Editor / Deploy, extinsa la lista sub
      1200 px), Harta si Recompara ca iconite, fara pastilele active.
- [ ] zona de sus ~100 px la 1440x900 (acum ~235).
- [ ] captura 1440 / 1366 / 1024, amandoua temele, langa macheta; „da"
      de la Mihai.

**Conectarea (macheta A, fara „Deschide un instantaneu")** — criteriile se
scriu cand se incepe ecranul.

**Editorul (macheta A, cu Ctrl P)** — idem.

**Deploy (macheta A, cu lista lunga si butonul Cauta)** — idem.

**Comune**

- [ ] poarta verde: `unelte/verifica.sh`
- [ ] `STARE.md` actualizat
- [ ] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. lista: randurile de sus, panoul de filtre, meniul „...", bara stransa;
2. conectarea; 3. editorul; 4. deploy-ul.

## Jurnal de lucru

- **2026-12-08** Deschisa. Machetele A alese de Mihai: lista (doua randuri,
  filtrele intr-un panou, bara stransa la 1024), conectarea (bara de actiune
  jos, fara instantaneu), editorul (un singur antet, Ctrl P), deploy-ul
  (planul ca tabel cu scriptul pasului ales; de la 12 pasi: randuri joase,
  cautare cu buton, filtre, scriptul strans).
- **2026-12-08** Lista: antetul pe doua randuri, panoul „Filtre" (strat peste
  ecran, nu `PopupWindow`: meniurile din el sunt deja popup-uri), meniul
  „...", Deschide / + doar pe randul ales sau sub mouse, bara stransa sub
  1200 px (`EcranAplicatie::bara_stransa`, anuntat din shell prin
  `ingusta` / `ingustare-schimbata` doar la trecerea pragului). Pragurile
  antetului se iau pe latimea ecranului fara bara (1150 / 1000 px). Testul
  nou s-a vazut cazand pe un rand prea lat si pe un clic fara efect.

## Ce a iesit altfel decat planul

