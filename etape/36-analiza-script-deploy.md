# Etapa 36 — Analiza unui script de deploy: ce obiecte atinge si ce schimba

**Stare:** ACTIVA
**Branch:** claude/hopeful-dirac-1uw8en (adus la zi cu `claude/clever-cerf-hjk2qh`)
**Deschisa:** 2026-12-06 · **Incheiata:** —

## Scop

Mihai da un fisier `.sql` de deploy (mai multe batch-uri, `GO`, `IF EXISTS
... DROP`, `CREATE` / `ALTER`) si o baza; GMotion spune, pentru fiecare
obiect pe care il atinge scriptul, ce s-ar intampla: nou, identic cu ce e in
baza, modificat (si cat), de sters, sau o comanda care ar cadea. Azi trebuie
deschis scriptul de mana si comparat obiect cu obiect.

## Criterii de terminare

- [x] `core::script`: din textul scriptului, lista instructiunilor care
      creeaza / modifica / sterg obiecte (procedura, functie, view, trigger,
      tabel, altele), cu schema, nume, linia si, pentru module, textul
      batch-ului. Nu se pacaleste cu `CREATE` din comentarii, string-uri sau
      din corpul unei proceduri (`CREATE TABLE #t`), si nici cu tabele
      temporare. Teste pe fiecare caz si pe scriptul real
      `uspD406_ComputeData_AssetData.sql` (`IF EXISTS ... DROP` + `CREATE`).
- [x] Antetul se compara fara sa conteze `CREATE` / `ALTER` / `CREATE OR
      ALTER` si `PROC` / `PROCEDURE`: acelasi corp nu iese „modificat" doar
      din cauza lor.
- [x] `diff-obiecte::analiza_script`: scriptul contra obiectelor unei baze,
      **prin acelasi `compara`** ca lista (un singur motor). Stari: nou,
      identic, modificat (cu rezumat si scor), de sters, stergere fara
      obiect, criptat, doar existenta (tabele si altele, necomparate).
      Avertizari: `ALTER` pe un obiect care nu exista, `CREATE` pe unul care
      exista fara `DROP` inainte. `DROP` urmat de `CREATE` = efectul final.
- [x] `cli`: `gmotion analizeaza-script --script X.sql --baza B` cu sursa
      server sau instantaneu, text si `--json`; probat **pe binarul
      adevarat** (teste in `cli/tests/cli.rs`).
- [x] Coduri de eroare noi in `JURNAL.md` si `CRATE.md`; `CRATE.md`-urile
      atinse la zi.
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

Fereastra (ecranul cu lista din script, din conexiunea deja facuta in
ecranul de conectare) e pasul urmator, cu macheta inainte: nu intra aici.

## Pasi

1. `core::script` cu teste.
2. `diff-obiecte::analiza_script` cu teste.
3. `gmotion analizeaza-script`, teste pe binar.
4. Documente, poarta, push.

## Jurnal de lucru

- **2026-12-06** Criteriile scrise. Mihai: compararea e contra unei baze de
  pe server (in fereastra, din conexiunea facuta in ecranul de conectare);
  `cli` intai, fereastra dupa.
- **2026-12-06** `core::script`, `diff-obiecte::analiza_script`,
  `gmotion analizeaza-script` (probat pe binar pe scriptul real, contra unui
  instantaneu cu procedura identica / cu o linie lipsa / fara procedura).
  Poarta verde; wasm32 si windows-msvc sarite (tintele lipsesc in
  container). Ramane proba lui Mihai pe un server real (`STARE.md`).
- **2026-12-06** Acoperirea, la cererea lui Mihai: corpus de 26 de scripturi
  (SSMS, stub `sp_executesql`, `EXEC('...')`, `USE`, `SET`, date, indecsi,
  drepturi, `sp_rename`, `sqlcmd`, UTF-16). Initial 18/26; acum 26/26, ca
  test (`diff-obiecte/tests/scripturi.rs`), vazut cazand cu o asteptare
  stricata. Cel mai grav gasit: `SET QUOTED_IDENTIFIER OFF` dat de script
  iesea „identic".
- **2026-12-06** Stres, la cererea lui Mihai: fuzz 1M, scripturi uriase,
  26 de cazuri grele (`tests/date/scripturi-grele/`, test separat). O panica,
  doua incetiniri patratice si sapte forme gresite gasite si reparate
  (`JURNAL.md`). Ramas: `ALTER TABLE ADD` pe coloana existenta, continutul
  fisierelor `:r`.
- **2026-12-06** Script amestecat (cazul 27): obiect cu obiect corect, dar
  tabelele fara detalii. `ALTER TABLE` citit si verificat pe coloanele din
  baza (cazul 28, test vazut cazand).
- **2026-12-06** Mihai: comentariile nu conteaza la analiza scriptului.
  Cazurile 23, 27 (view) si `s_comentariu_imbricat` trec pe „identic".

## Ce a iesit altfel decat planul

Se completeaza la incheiere.
