# Etapa 38 — Modulul `upgrade`: verificarile de dinainte si de dupa upgrade

**Stare:** INCHEIATA
**Branch:** claude/friendly-darwin-c20mql
**Deschisa:** 2026-12-06 · **Incheiata:** 2026-12-06

## Scop

Ghidul de upgrade CORE cere cateva lucruri care azi se verifica de mana si se
uita usor: colatia `SQL_Latin1_General_CP1_CS_AS`, triggerele de pe
`Document` / `DocumentDetail` reactivate dupa deployer, ordinea triggerelor
din `11_trigger_order.sql`, extended property `LicensingServer`, porturile.
La final, `gmotion upgrade verifica --baza U` le spune pe toate, fiecare cu
stare si motiv. Partea „verificari" din pasul D al
`cercetare/upgrade-analiza.md`; pachetul pentru productie ramane (depinde de
proba F-D7).

## Criterii de terminare

- [x] `db`: starea unei baze pentru upgrade (colatia serverului si a bazei,
      triggerele de pe `dbo.Document` / `dbo.DocumentDetail` cu activ /
      dezactivat, triggerele marcate `First` / `Last` pe fiecare eveniment,
      valoarea `LicensingServer`) citita de pe server; in instantaneu camp
      optional; dintr-un instantaneu fara ea, eroare cu cod nou. Teste pe
      fixture si pe interogare.
- [x] `platforma`: un port TCP raspunde sau nu, cu timeout; test pe un port
      deschis local si pe unul inchis.
- [x] `module/upgrade`: din stare, lista de verificari (cod stabil, stare
      ok / avertizare / eroare, detaliu): colatia server + baza, triggerele
      active, ordinea `First` din `11_trigger_order.sql` (lista in cod, cu
      sursa), `LicensingServer` de forma `host:15151`, porturile din ghid.
      Logica pura, teste pe fiecare verificare, si pe trecut si pe cazut.
- [x] `cli`: `gmotion upgrade verifica --baza B [--porturi HOST]`, server
      sau `--sursa`, text si `--json`; o verificare cazuta da cod de iesire
      nenul cu cod de eroare, dupa raport. Probat pe binar.
- [x] coduri noi in `JURNAL.md` si `CRATE.md`-uri; documentele la zi.
- [ ] proba pe serverul lui Mihai, pe o baza UPGRADE reala (comanda in
      `STARE.md`): verificarile spun ce stie el ca e adevarat. Adaugat pe
      drum: interogarile de stare n-au rulat niciodata pe SQL Server.
      **Ramas deschis la inchidere** (Mihai: „mergi pana la capat", fara
      acces la server); comanda e in `STARE.md`
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. `db`: interogarea, modelul, instantaneul;
2. `platforma`: portul TCP;
3. modulul: verificarile;
4. `cli`, documentele.

## Jurnal de lucru

- **2026-12-06** Deschisa cu criteriile scrise inainte de cod, cat Mihai nu
  are acces („fa ce ai de facut si de verificat").

- **2026-12-06** Facute toate, in afara de proba reala; poarta verde (993
  de teste). Pe drum:
  - un test pe binar a cazut pe ordinea triggerelor: datele din test aveau
    un trigger repetat pe fiecare eveniment, nu grupat cum il da `db`.
    Testul era gresit; verificarea s-a facut oricum mai robusta (cauta in
    toate triggerele cu numele dat);
  - pe `--json`, mesajele de progres merg pe iesirea de erori inaintea
    erorii JSON; testul cauta JSON-ul dupa ele (asa e contractul `cli`);
  - detaliul ordinii listeaza cel mult 5 nume, plus cate au ramas: lista
    intreaga facea tabelul de sute de coloane.

## Ce a iesit altfel decat planul

- Verificarile s-au putut face toate fara server, pe instantanee construite
  de mana; ce lipseste e dovada ca interogarile merg pe SQL Server.
- Doua teste au cazut din cauza datelor de test, nu a codului (vezi
  jurnalul); regula din `CLAUDE.md` („prima ipoteza e testul") a tinut.
