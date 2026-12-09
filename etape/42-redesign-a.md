# Etapa 42 — Redesign-ul A, ecran cu ecran (2026-12-08)

**Stare:** ACTIVA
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

- [x] randul 1: starile ca file cu numarul in ele, fila activa subliniata;
      progresul intr-un singur loc (inel + „1/8 revizuite · 0 in plan");
      Deploy (N) singurul buton albastru, dreapta sus.
- [x] randul 2: cautarea (Ctrl F), baza (doar cu mai multe baze), tipurile,
      butonul „Filtre" cu numarul filtrelor active, pastilele filtrelor
      active cu ×, apoi la dreapta Harta (Ctrl H), Recompara si „...".
- [x] panoul „Filtre": stare, impact, operatie, creat, modificat, similar,
      resetarea si „N din M obiecte"; fara filtre active butonul e simplu.
- [x] meniul „...": toate vizibilele in plan (cu / fara cele deja
      deployate), Export CSV, Ajutor F1, Deconecteaza.
- [x] Recompara care ruleaza se inlocuieste pe loc cu textul, numarul,
      bara si Opreste, pe randul 2.
- [x] Deschide / + apar pe randul selectat sau sub mouse, nu pe fiecare rand.
- [x] la 1366: cautarea 260 px, Harta fara „Ctrl H"; la 1024: bara laterala
      stransa singura (regula de la Editor / Deploy, extinsa la lista sub
      1200 px), Harta si Recompara ca iconite, fara pastilele active.
- [x] zona de sus ~100 px la 1440x900 (acum ~235).
- [x] captura 1440 / 1366 / 1024, amandoua temele, langa macheta; „da"
      de la Mihai (2026-12-09, pe perechile 1440 / 1366 / 1024 / Light 1440;
      meniul „..." vazut in captura cu `--meniu-mai`).

**Conectarea (macheta A, fara „Deschide un instantaneu")**

- [x] antetul: „Conexiuni · ce se compara cu ce"; legatura instantaneului
      doar cand unul e incarcat (cu numele lui). Deschiderea ramane, in
      lista goala a lui Before („sau deschide un instantaneu").
- [x] eticheta bazei langa rol, in culoarea rolului (Before / After);
      „nealeasa", cenusie, fara baza.
- [x] conexiunea pe doua randuri; „Conecteaza" (albastru cat nu e conectat)
      face proba si aduce bazele dintr-o data; conectat devine
      „Reconecteaza", iar sub el starea cu „Deconecteaza". Fara „Testeaza".
- [x] „Aceeasi conexiune": After intr-un singur rand, cu „Alta conexiune".
- [x] lista bazelor: filtru cu numarul lor, RECENTE (cel mult 3, din
      sesiuni) apoi TOATE, randuri de 30 px; goala: cei trei pasi, cel de
      acum aprins, cei facuti verzi.
- [x] bara de jos: drumul Before -> After (cu serverele, „Se citeste, nu se
      scrie nimic" sau ce lipseste), sesiunea anterioara cu Continua /
      Ignora, Compara cu „Ctrl+Enter"; eroarea compararii si nota de instanta
      tot acolo.
- [ ] perechile gata 1440 / gol 1440 / doua servere 1366 / eroare 1024
      (Light) langa macheta; „da" de la Mihai. Diferente de aprobat: fara
      bara mica de progres la sesiune (textul progresului in locul ei),
      parola nu se inroseste la eroare (eroarea nu spune ca e parola),
      „Reconecteaza" ramane cu text la 1024, pasul 2 nu-si schimba textul
      la eroare.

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

- **2026-12-09** Conectarea: `ListaBaze` si `PanouParte` rescrise,
  `Conectare::baze_ordonate` (recentele primele, doar baze de pe server),
  `Parte::deconecteaza` + `Stare::deconecteaza_partea` pentru legatura din
  macheta. Bara de jos a primit inaltime explicita: fara ea listele lungi o
  impingeau afara din ecran. `captura_conectare` are `--scara` si
  `--situatie gol|eroare`, ca perechea sa fie zona ecranului din aplicatie
  la scara ei (0.85 la 768 px inaltime). Testul butonului Compara cauta acum
  pe o linie la 100 px de marginea dreapta.

## Ce a iesit altfel decat planul

