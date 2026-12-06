# Etapa 39 — Modulul `upgrade`: pachetul pentru productie

**Stare:** INCHEIATA (proba pe o baza reala in asteptare)
**Branch:** claude/friendly-darwin-c20mql
**Deschisa:** 2026-12-06 · **Incheiata:** 2026-12-06

## Scop

Ghidul cere „salvam toate modificarile ca sa le refacem repede pe productie".
La final, `gmotion upgrade pachet --martor M --upgrade U --productie P
--director D` scrie un director cu pasii upgrade-ului in ordinea din ghid:
scripturile SQL (triggere, licenta, ordinea triggerelor, obiectele
personalizate refacute in editor, scripturile clientului) si pasii manuali
(deployer, installer, licenta, tool-ul de migrare) intr-o lista de bifat,
plus un manifest cu amprentele. `gmotion upgrade verifica-pachet` spune daca
fisierele au fost atinse de atunci. GMotion doar scrie `.sql` (decizia
„Ruleaza", `JURNAL.md`).

## Criterii de terminare

- [x] `module/upgrade::pachet`: din analiza, numele bazei de productie, gazda
      licentei, fisierele obiectelor refacute si scripturile clientului,
      fisierele pachetului in ordinea din ghid, fiecare `.sql` cu BOM UTF-8,
      `\r\n`, `USE [P]` + garda `DB_NAME()`; numele cu `]` / `'` scapate.
      Scripturile clientului copiate octet cu octet. Teste pe fiecare pas si
      pe ordine.
- [x] `00-CITESTE.txt`: pasii, manuali si scripturi, numerotati si de bifat;
      conflictele refacute si cele **nerefacute** (fara text final in
      editor), personalizarile sterse de deployer, ce n-a intrat si de ce.
- [x] obiectele refacute vin din textele finale ale modulului 1 (editorul /
      `gmotion editare`, Before = MARTOR, After = UPGRADE), scrise prin
      acelasi `deploy` (garda, revenire), cu baza de productie; un text final
      egal cu versiunea noua nu intra. Fara conflicte refacute, pasul lipseste
      si se spune.
- [x] `manifest.json`: ordinea, felul fiecarui pas, SHA-256 pe fiecare fisier,
      bazele, momentul. `verifica-pachet` raporteaza fisierele schimbate,
      lipsa sau in plus, cu cod de eroare daca exista.
- [x] `cli`: `upgrade pachet` si `upgrade verifica-pachet`, server sau
      `--sursa`, text si `--json`; directorul se scrie intreg sau deloc;
      probat pe binar, inclusiv cu un text final facut cu `gmotion editare`.
- [x] coduri noi in `JURNAL.md` / `CRATE.md`; documentele la zi.
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. `pachet.rs` in modul: SQL-urile, lista, manifestul, verificarea;
2. `cli`: citirea, compararea pentru textele finale, scrierea;
3. testele pe binar, documentele.

## Jurnal de lucru

- **2026-12-06** Deschisa cu criteriile scrise inainte de cod. Mihai: „mergi
  pana la capat, ca sa am pe ce sa ma uit".
- **2026-12-06** `pachet.rs` (11 teste), `upgrade pachet` si
  `upgrade verifica-pachet` in `cli`, probate pe binar cu un text final facut
  cu `gmotion editare`; numele de productie cu `]`, `'` si linie noua
  verificate. Neprobat: rularea scripturilor pe SQL Server.

## Ce a iesit altfel decat planul

- Proba F-D7 nu s-a facut (nu exista server); in loc sa astept, pachetul cere
  `sqlcmd -b` in fiecare antet si in lista de bifat, iar fiecare script se
  pazeste singur (`USE` + garda + `SET NOEXEC ON`).
- Numerotarea pasilor a iesit fixa (1-11) cu goluri pentru pasii lipsa, nu
  continua cum scria analiza: doua pachete se compara pas cu pas.
- Revenirea pasului 9 reface versiunea noua, nu pe cea din MARTOR: pe
  productie, inainte de pasul 9, obiectul e deja cel lasat de deployer.
