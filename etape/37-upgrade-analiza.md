# Etapa 37 — Modulul `upgrade`: analiza MARTOR / UPGRADE

**Stare:** ACTIVA
**Branch:** claude/friendly-darwin-c20mql (pornit din `claude/hopeful-dirac-1uw8en`)
**Deschisa:** 2026-12-06 · **Incheiata:** —

## Scop

La un upgrade CORE, scriptul „comparatie baze de date" si Araxis gasesc azi
de mana obiectele personalizate de client pe care deployer-ul le-a
suprascris. La final, `gmotion upgrade analiza --martor M --upgrade U` le
gaseste singur, din aceleasi date, fara intervale de timp scrise de mana si
fara tabele de lucru in bazele clientului. Analiza completa si ordinea
etapelor: `cercetare/upgrade-analiza.md` (pasii A + B de acolo, alesi de
Mihai pe 2026-12-06).

## Criterii de terminare

- [ ] `db`: evenimentele DDL din `dbo.InstallationDataDDLEvents` (perechile
      distincte obiect / program) se citesc de pe server cand tabela exista,
      si lista goala cand nu exista (nu eroare); intra in instantaneu ca
      camp optional, deci instantaneele vechi se citesc in continuare.
      Teste pe fixture si pe interogare.
- [ ] `module/upgrade`, crate nou, modulul 2: se inregistreaza in
      `Registru` fara sa atinga `diff-obiecte`; directia dependentelor
      verificata de poarta.
- [ ] valurile de instalare se detecteaza din `modify_date` (cel putin N
      obiecte cu goluri sub G secunde; N si G parametri, implicit 50 si 120),
      fara date scrise de mana. Teste pe date construite de mana, inclusiv
      marginile (exact N, gol exact G, obiecte fara data).
- [ ] fiecare obiect primeste o clasa: standard, custom pastrat, **custom
      suprascris** (conflict), custom sters, nou in versiune, standard
      schimbat, standard sters; cu motivul (valul, programul din evenimente,
      textul identic / diferit prin normalizarea din `core`, nu a doua
      comparare). Evenimentele DDL bat euristica cand exista. Obiectele de
      replicare (`syncobj`, `SYNC_HO_TO`) ies din analiza.
- [ ] `cli`: `gmotion upgrade analiza --martor M --upgrade U` pe server sau
      `--sursa instantaneu.json`, text (conflictele intai), `--json`,
      `--csv`, `--val-min`, `--val-gol`; probat pe binarul adevarat
      (iesire, cod de iesire, eroare pe baza lipsa).
- [ ] coduri de eroare noi in `JURNAL.md`; `CRATE.md` pentru crate-ul nou si
      pentru cele atinse; `ARHITECTURA.md` si `README.md` la zi.
- [ ] poarta verde: `unelte/verifica.sh`
- [ ] `STARE.md` actualizat
- [ ] `JURNAL.md` completat, daca s-a luat vreo decizie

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

## Ce a iesit altfel decat planul
