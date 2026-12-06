# gmotion-modul-upgrade

<!-- api-hash: efe086d16190baa7 -->

## Rol

Modulul 2: analiza unui upgrade CharismaERP CORE. Doua copii ale aceleiasi
baze de productie, MARTOR (inainte) si UPGRADE (dupa deployer); modulul spune
ce obiecte personalizate de client a suprascris deployer-ul. Inlocuieste
scriptul „comparatie baze de date" si intervalele de timp scrise de mana.
Analiza si ordinea etapelor: `cercetare/upgrade-analiza.md`.

## Nu face

- **Nu citeste din baza.** Primeste obiectele si evenimentele DDL prin
  `gmotion_db::SursaObiecte` (`obiecte`, `evenimente_ddl`).
- **Nu compara texte cu alt motor.** „Acelasi text" e
  `gmotion_core::normalizeaza` egal, ca in lista modulului 1.
- **Nu depinde de `diff-obiecte`.** Merge-ul conflictelor se face in editorul
  modulului 1, legat prin `cli` / `app` (etapa C din analiza), nu prin import.
- **Nu creeaza tabele de lucru in bazele clientului** (`_ObiecteModiff` din
  scriptul de mana).
- **Nu scrie pe disc.** `csv` intoarce octetii; scrierea e a apelantului.

## API public

| Zona | Ce ofera |
|---|---|
| `valuri` | `Praguri` (`minim_obiecte` 50, `gol_maxim_s` 120), `valuri(date, praguri) -> Vec<Val>`, `Val::contine(data)`, `secunde(data)` (`AAAA-LL-ZZ HH:MM:SS` -> secunde de la 1970) |
| `clasificare` | `analizeaza(martor, ev_martor, upgrade, ev_upgrade, praguri) -> Analiza`; `Analiza` (`randuri`, `valuri_martor`, `valuri_upgrade`, `valuri_custom_martor`, `evenimente_*`, `excluse_replicare`, `fara_data`, `numaratoare()`, `conflicte()`); `Rand` (`id`, `tip`, `clasa`, `motive`, `modificat_*`, `programe_noi`); `Clasa` (`TOATE`, `eticheta`, `cere_lucru`); `DEPLOYER` |
| `verificari` | `verifica(stare) -> Vec<Verificare>` (colatii, triggerele active pe `Document` / `DocumentDetail`, ordinea `ORDINE_PRIMUL` din `11_trigger_order.sql`, `LicensingServer` = `host:15151`), `porturi(gazda, rezultate)`; `Verificare` (`cod` stabil, `titlu`, `nivel`, `detaliu`), `Nivel` (`Ok` / `Avertizare` / `Eroare`), `PORTURI`, `COLATIE`, `PORT_LICENTA`, `TABELE_TRIGGERE` |
| `export` | `csv(analiza) -> Vec<u8>`: BOM, `;`, un rand pe obiect, campurile prin `gmotion_platforma::csv` |
| `modul` | `ModulUpgrade` — declaratia catre `Registru` (`upgrade/analiza`, `upgrade/verifica`, cerinte `DouaCuMapare`) |
| radacina | `NUME` = `"upgrade"` |

## Invariante

1. **Un obiect din MARTOR e personalizat** daca ultima lui modificare nu cade
   intr-un val de instalare **si** evenimentele DDL nu arata ca l-a atins doar
   deployer-ul. Un val in care majoritatea obiectelor n-au deployer-ul in
   evenimente e val de **personalizare** (pachet de scripturi), nu de
   instalare. Fara data si fara evenimente: standard, numarat in `fara_data`.
2. **Clasa vine din doua intrebari:** personalizat in MARTOR? si acelasi text
   in UPGRADE (prin normalizare)? Lipsa dintr-o parte da `*_sters` /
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

## Erori tipice

| Simptom | Cauza probabila | Unde |
|---|---|---|
| totul iese „custom" | baza mica sau valuri sub `minim_obiecte`; scade `--val-min` | `valuri.rs` |
| un val de instalare lung e rupt in bucati | deployer-ul a stat peste `gol_maxim_s` intre obiecte; creste `--val-gol` | `valuri.rs` |
| o personalizare stiuta iese „standard" | data ei cade intr-un val (facuta in ziua unui upgrade) si evenimentele lipsesc | `clasificare.rs`, invarianta 1 |
| „fara data" in raport | instantaneu scris inainte de etapa 25 | refa instantaneul |

Modulul nu are coduri de eroare proprii: nu face I/O (porturile le verifica
`platforma::retea`, chemata de `cli`), iar o data stricata nu
opreste analiza. Erorile de citire sunt `GM-DB-*`, cele de argumente si scriere
`GM-CLI-*`.

## Testare

`cargo test -p gmotion-modul-upgrade`: valurile pe date construite de mana
(margini: exact N, gol exact G, date stricate, ordine), clasificarea pe
fiecare clasa, evenimentele care bat euristica, replicarea, potrivirea fara
majuscule, CSV-ul. Pe binar: `cli/tests/cli.rs` (`upgrade_*`).

## Depanare

```
gmotion upgrade analiza --server SRV --martor MARTOR_X --upgrade UPGRADE_X --csv r.csv
gmotion upgrade analiza --sursa inst.json --martor MARTOR_X --upgrade UPGRADE_X --toate --json
gmotion upgrade verifica --server SRV --baza UPGRADE_X --porturi SRV
gmotion instantaneu --server SRV --baze MARTOR_X,UPGRADE_X -o upgrade.json   # bug -> fixture
```

Jurnalul are tinta `gmotion::upgrade`. Fiecare rand isi spune motivele
(`motive`), in ordinea in care s-a decis.
