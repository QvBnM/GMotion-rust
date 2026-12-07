# gmotion-modul-upgrade

<!-- api-hash: 125e07925da4267c -->

## Rol

Modulul 2: analiza unui upgrade CharismaERP CORE. Doua copii ale aceleiasi
baze de productie, MARTOR (inainte) si UPGRADE (dupa deployer); modulul spune
ce obiecte personalizate de client a suprascris deployer-ul. Inlocuieste
scriptul „comparatie baze de date" si intervalele de timp scrise de mana.
Analiza si ordinea etapelor: `cercetare/upgrade-analiza.md`.

## Nu face

- **Nu citeste din baza.** Primeste obiectele si evenimentele DDL prin
  `gmotion_db::SursaObiecte` (`obiecte`, `evenimente_ddl`).
- **Nu compara texte cu alt motor.** „Acelasi text" e regula listei
  modulului 1, pe functiile din `core`: `normalizeaza`, `hinturi`,
  `amprenta_comentarii` egale si aceleasi setari de creare (cand se stiu).
- **Nu depinde de `diff-obiecte`.** Merge-ul conflictelor se face in editorul
  modulului 1, legat prin `cli` / `app` (etapa C din analiza), nu prin import.
- **Nu creeaza tabele de lucru in bazele clientului** (`_ObiecteModiff` din
  scriptul de mana).
- **Nu scrie pe disc.** `csv` si `pachet::construieste` intorc octetii;
  scrierea e a apelantului.
- **Nu scrie deploy-ul obiectelor refacute.** Il scrie deploy-ul modulului 1
  (`cli` il cheama si da fisierele rezultate); pachetul doar le pune la pasul 9
  si le amprenteaza. **Nu ruleaza nimic pe server.**

## API public

| Zona | Ce ofera |
|---|---|
| `valuri` | `Praguri` (`minim_obiecte` 50, `gol_maxim_s` 120), `valuri(date, praguri) -> Vec<Val>`, `Val::contine(data)`, `secunde(data)` (`AAAA-LL-ZZ HH:MM:SS` -> secunde de la 1970) |
| `clasificare` | `analizeaza(martor, ev_martor, upgrade, ev_upgrade, praguri) -> Analiza`; `Analiza` (`randuri`, `valuri_martor`, `valuri_upgrade`, `valuri_custom_martor`, `evenimente_*`, `excluse_replicare`, `fara_data`, `numaratoare()`, `conflicte()`); `Rand` (`id`, `tip`, `clasa`, `motive`, `modificat_*`, `programe_noi`); `Clasa` (`TOATE`, `eticheta`, `cere_lucru`); `DEPLOYER` |
| `verificari` | `verifica(stare) -> Vec<Verificare>` (in romana; `verifica_in(stare, limba)` in limba data, aceleasi coduri si niveluri) (colatii, triggerele active pe `Document` / `DocumentDetail`, ordinea `ORDINE_PRIMUL` din `11_trigger_order.sql`, `LicensingServer` = `host:15151`), `porturi(gazda, rezultate)`; `Verificare` (`cod` stabil, `titlu`, `nivel`, `detaliu`), `Nivel` (`Ok` / `Avertizare` / `Eroare`), `PORTURI`, `COLATIE`, `PORT_LICENTA`, `TABELE_TRIGGERE` |
| `export` | `csv(analiza) -> Vec<u8>`: BOM, `;`, un rand pe obiect, campurile prin `gmotion_platforma::csv` |
| `pachet` | `construieste(IntrarePachet) -> Pachet` (fisierele in ordinea din ghid + `Manifest`), `verifica_pachet(manifest, gasite) -> Vec<ProblemaPachet>` (`Lipsa` / `Schimbat` / `InPlus`), `amprenta(octeti)` (SHA-256 hex); `Fisier`, `FelPas`, `PasManifest`, `FisierManifest`, `VERSIUNE_MANIFEST`, `MANIFEST`, `DIR_REFACUTE`, `DIR_SCRIPTURI` |
| `modul` | `ModulUpgrade` — declaratia catre `Registru` (`upgrade/analiza`, `upgrade/verifica`, cerinte `DouaCuMapare`) |
| radacina | `NUME` = `"upgrade"` |

## Invariante

1. **Un obiect din MARTOR e personalizat** daca ultima lui modificare nu cade
   intr-un val de instalare **si** evenimentele DDL nu arata ca l-a atins doar
   deployer-ul. Un val in care majoritatea obiectelor n-au deployer-ul in
   evenimente e val de **personalizare** (pachet de scripturi), nu de
   instalare. Fara data si fara evenimente: standard, numarat in `fara_data`.
2. **Clasa vine din doua intrebari:** personalizat in MARTOR? si acelasi text
   in UPGRADE (regula listei modulului 1: un comentariu sau un hint schimbat
   e alt text, spatiile nu)? Lipsa dintr-o parte da `*_sters` /
   `nou_in_versiune`. `custom_suprascris` = personalizat si alt text.
3. **Valul:** goluri **sub** `gol_maxim_s` intre modificari consecutive (la
   exact atat se rupe), cel putin `minim_obiecte` obiecte. Datele care nu se
   pot citi nu intra in niciun val.
4. **Doar ce se compara ca text** (`gmotion_core::TIPURI_OBIECTE`); tabelele
   si replicarea (`syncobj`, `SYNC_HO_TO`) ies, cele de replicare numarate.
5. **Potrivirea pe nume nu tine cont de majuscule**, intre baze si in
   evenimente; evenimentele se potrivesc pe nume fara schema (tabela de audit
   nu are schema stiuta), deci doua obiecte cu acelasi nume in scheme diferite
   impart programele.
6. **Ordinea randurilor e ordinea claselor** (conflictele intai), apoi numele.
7. **Verificarile:** eroare = de reparat inainte de productie (colatie, trigger
   ramas dezactivat, ordine nerefacuta, licenta lipsa sau stricata);
   avertizare = de privit (trigger din `11_trigger_order` care nu exista in
   versiunea asta, port inchis: serverul de aplicatie poate fi alta masina,
   alt port de licenta). Codurile verificarilor nu se schimba.
8. **Pachetul:** numerele pasilor sunt fixe (un pas lipsa lasa gol, ca doua
   pachete sa se poata compara); fiecare script scris de modul are BOM, CRLF,
   `USE [productie]` + garda `DB_NAME()` cu `SET NOEXEC ON` (numele bazei ca
   argument al lui `RAISERROR`, `]` si `'` dublate) si se termina cu
   `SET NOEXEC OFF`; scripturile clientului se copiaza octet cu octet, cu
   nume facut sigur (fara cale). Manifestul acopera fiecare fisier in afara
   de el insusi. O personalizare suprascrisa e `refacuta` (text final),
   `pastrata pe versiunea noua` (text final = UPGRADE) sau `nerefacuta`, si
   lista de bifat le spune pe toate.

## Erori tipice

| Simptom | Cauza probabila | Unde |
|---|---|---|
| totul iese „custom" | baza mica sau valuri sub `minim_obiecte`; scade `--val-min` | `valuri.rs` |
| un val de instalare lung e rupt in bucati | deployer-ul a stat peste `gol_maxim_s` intre obiecte; creste `--val-gol` | `valuri.rs` |
| o personalizare stiuta iese „standard" | data ei cade intr-un val (facuta in ziua unui upgrade) si evenimentele lipsesc | `clasificare.rs`, invarianta 1 |
| `verifica-pachet` da `schimbat` | fisierul a fost deschis si salvat (alt sfarsit de rand, alt BOM) intre UPGRADE si productie; refa pachetul | `pachet.rs`, `verifica_pachet` |
| o personalizare stiuta e „nerefacuta" | textul final lipseste sau e facut pe alta versiune a obiectului (atunci `cli` o spune) | editorul modulului 1, Before = MARTOR, After = UPGRADE |
| „fara data" in raport | instantaneu scris inainte de etapa 25 | refa instantaneul |

Modulul nu are coduri de eroare proprii: nu face I/O (porturile le verifica
`platforma::retea`, chemata de `cli`), iar o data stricata nu
opreste analiza. Erorile de citire sunt `GM-DB-*`, cele de argumente si scriere
`GM-CLI-*`.

## Testare

`cargo test -p gmotion-modul-upgrade`: valurile pe date construite de mana
(margini: exact N, gol exact G, date stricate, ordine), clasificarea pe
fiecare clasa, evenimentele care bat euristica, replicarea, potrivirea fara
majuscule, CSV-ul, pachetul (ordinea pasilor, garda si scaparea numelui,
licenta, scripturile copiate, lista de bifat, verificarea). Pe binar: `cli/tests/cli.rs` (`upgrade_*`).

## Depanare

```
gmotion upgrade analiza --server SRV --martor MARTOR_X --upgrade UPGRADE_X --csv r.csv
gmotion upgrade analiza --sursa inst.json --martor MARTOR_X --upgrade UPGRADE_X --toate --json
gmotion upgrade verifica --server SRV --baza UPGRADE_X --porturi SRV
gmotion upgrade pachet --server SRV --martor MARTOR_X --upgrade UPGRADE_X --productie PROD --scripturi scr -d pachet
gmotion upgrade verifica-pachet -d pachet
gmotion instantaneu --server SRV --baze MARTOR_X,UPGRADE_X -o upgrade.json   # bug -> fixture
```

Jurnalul are tinta `gmotion::upgrade`. Fiecare rand isi spune motivele
(`motive`), in ordinea in care s-a decis.
