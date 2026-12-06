# Etapa 37 — Modulul `upgrade`: analiza MARTOR / UPGRADE

**Stare:** INCHEIATA
**Branch:** claude/friendly-darwin-c20mql (pornit din `claude/hopeful-dirac-1uw8en`)
**Deschisa:** 2026-12-06 · **Incheiata:** 2026-12-06

## Scop

La un upgrade CORE, scriptul „comparatie baze de date" si Araxis gasesc azi
de mana obiectele personalizate de client pe care deployer-ul le-a
suprascris. La final, `gmotion upgrade analiza --martor M --upgrade U` le
gaseste singur, din aceleasi date, fara intervale de timp scrise de mana si
fara tabele de lucru in bazele clientului. Analiza completa si ordinea
etapelor: `cercetare/upgrade-analiza.md` (pasii A + B de acolo, alesi de
Mihai pe 2026-12-06).

## Criterii de terminare

- [x] `db`: evenimentele DDL din `dbo.InstallationDataDDLEvents` (perechile
      distincte obiect / program) se citesc de pe server cand tabela exista,
      si lista goala cand nu exista (nu eroare); intra in instantaneu ca
      camp optional, deci instantaneele vechi se citesc in continuare.
      Teste pe fixture si pe interogare.
- [x] `module/upgrade`, crate nou, modulul 2: se inregistreaza in
      `Registru` fara sa atinga `diff-obiecte`; directia dependentelor
      verificata de poarta.
- [x] valurile de instalare se detecteaza din `modify_date` (cel putin N
      obiecte cu goluri sub G secunde; N si G parametri, implicit 50 si 120),
      fara date scrise de mana. Teste pe date construite de mana, inclusiv
      marginile (exact N, gol exact G, obiecte fara data).
- [x] fiecare obiect primeste o clasa: standard, custom pastrat, **custom
      suprascris** (conflict), custom sters, nou in versiune, standard
      schimbat, standard sters; cu motivul (valul, programul din evenimente,
      textul identic / diferit prin normalizarea din `core`, nu a doua
      comparare). Evenimentele DDL bat euristica cand exista. Obiectele de
      replicare (`syncobj`, `SYNC_HO_TO`) ies din analiza.
- [x] `cli`: `gmotion upgrade analiza --martor M --upgrade U` pe server sau
      `--sursa instantaneu.json`, text (conflictele intai), `--json`,
      `--csv`, `--val-min`, `--val-gol`; probat pe binarul adevarat
      (iesire, cod de iesire, eroare pe baza lipsa).
- [x] coduri de eroare noi in `JURNAL.md`; `CRATE.md` pentru crate-ul nou si
      pentru cele atinse; `ARHITECTURA.md` si `README.md` la zi. (Niciun cod
      nou: `cli` refoloseste `GM-CLI-001` / `005` / `007` / `008`.)
- [ ] proba pe o baza reala a lui Mihai (comanda in `STARE.md`): conflictele
      seamana cu ce dadea scriptul de mana. Adaugat pe drum: pe fixture nu se
      poate verifica daca pragul valurilor se potriveste bazelor reale. **Ramas
      deschis la inchidere** (Mihai fara acces, 2026-12-06: „fa ce ai de facut,
      ma uit dupa"); comanda e in `STARE.md`, iar daca nu seamana se deschide
      o etapa de reparatii
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. `db`: evenimentele DDL (model, trait cu implicit gol, server, instantaneu);
2. crate-ul `module/upgrade`: valurile, apoi clasificarea, cu teste;
3. `cli`: comanda, afisarea, `--json`, `--csv`, teste pe binar;
4. documentele.

## Jurnal de lucru

- **2026-12-06** Etapa deschisa, cu criteriile scrise inainte de cod. Sursa:
  ghidul de upgrade CORE 1.2 si scripturile primite de la Mihai (nu intra in
  repo: unul contine o parola in clar). Versiunea CORE din
  `InstallationDataProperties` ramane pe dinafara pana se stie cheia.

- **2026-12-06** Facute `db`, modulul, `cli` si documentele; poarta verde.
  Pe drum:
  - `modify_date` / `create_date` existau deja pe `Obiect` (etapele 25, 27),
    deci pasul A s-a redus la evenimentele DDL;
  - exportul CSV a cerut scaparea campurilor din `diff-obiecte`: mutata in
    `platforma::csv` (commit separat), nu copiata; singura schimbare de
    contract ceruta de modulul 2;
  - un test pe binar a cazut fiindca astepta eroarea `--json` pe iesirea
    standard; contractul `cli` o vrea pe cea de erori. Testul era gresit;
  - modulul nu se inregistreaza in fereastra pana are ecran (ar fi un buton
    fara nimic in spate).

- **2026-12-06** Verificat pe un instantaneu sintetic de 15.300 de obiecte
  (trei valuri de 4.000-6.000, 300 de personalizari atinse de SSMS, 30% din
  obiecte rescrise): 1,1 s, toate cele 300 gasite (87 suprascrise, 213
  pastrate). Inchisa cu proba reala in asteptare, ca sa inceapa etapa 38.

## Ce a iesit altfel decat planul

- Pasul A (date) era mai mic decat parea: datele de modificare existau deja.
- Contractul de modul a rezistat; a cerut doar `platforma::csv`.
- Nu s-a putut proba pe o baza reala; pragurile valului (50 / 120 s) sunt
  alese dupa scriptul de mana, nu masurate.
