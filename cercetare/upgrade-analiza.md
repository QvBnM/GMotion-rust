# Modulul `upgrade` — analiza

Sursa: „Ghid Upgrade CORE 1.2" (docx) si arhiva de scripturi `upgrade.zip`,
primite de la Mihai pe 2026-12-06. Versiunea ghidului nu e sigur ultima (nici
Mihai nu stie); analiza se reface daca apare alta. Documentul raspunde la o
singura intrebare: **ce parte din upgrade poate face GMotion, si in ce ordine
merita construita.**

Fisierele primite nu intra in repo: scriptul de verificare a tranzactiilor
contine un server, un utilizator si o parola in clar.

---

## 1. Cum arata upgrade-ul azi

Doua copii ale bazei de productie, restaurate din acelasi backup:

- **MARTOR_<Client>** — ramane cum era productia inainte de upgrade;
- **UPGRADE** — pe ea ruleaza `CharismaDatabaseDeployer` (noua versiune CORE).

Pasii din ghid, grupati dupa cine ii poate face:

| # | Pas | Natura | Poate GMotion? |
|---|---|---|---|
| 1 | backup productie, scriptare job-uri | operare server | nu (eventual lista job-urilor, mai tarziu) |
| 2 | kit-uri: prerechizite SQL / Core / RTL, CORE, LicSrv, tool migrare tranzactii | fisiere de pe share | nu |
| 3 | porturi: SQL 1433 TCP, Browser 1434 UDP, AppServer 9085 8001 8002 8003 8086 8011 29085, LicSrv 15151 | retea | **verificare** (conectare TCP) |
| 4 | instalare SQL Server: instanta `ERP`, Automatic, **colatie `SQL_Latin1_General_CP1_CS_AS`**, Mixed Mode, directoare pe D: | instalare | **verificare** colatie server + baza |
| 5 | restore MARTOR + UPGRADE | operare | **verificare** (ambele exista, acelasi backup) |
| 6 | `DISABLE TRIGGER ALL ON Document / DocumentDetail` | script | **da** (pas in pachet) |
| 7 | Deployer-ul pe UPGRADE; „salvam toate modificarile ca sa le refacem repede pe productie" | unealta externa | nu ruleaza deployer-ul; **da** pentru „salvam modificarile" |
| 8 | `ENABLE TRIGGER ALL ...` | script | **da** + verificare ca sunt active |
| 9 | Installer, LicSrv, FingerPrint, licenta XML, Configurator (MAIN: Data, Reports) | aplicatie | nu; **verificare** `LicensingServer` (extended property, scriptul „baza licentiata") |
| 10 | verificare alocari | functional | nu (rapoartele „alocari pe dimensiuni" sunt in .rar, de vazut) |
| 11 | script verificare tranzactii -> Excel | interogare | **da**: rulare + export CSV |
| 12 | tool migrare tranzactii (SQL TEXT, apoi SQL OBJECT) | unealta externa | nu |
| 13 | `11_trigger_order` | script | **da** (pas in pachet) + verificare ordine |
| 14 | **„comparatie baze de date" + Araxis Merge** | analiza + merge | **da — e miezul modulului** |
| 15 | `01_update_Attribute`, `02_update Modele de contare` | script de date | **da** (pas in pachet) |
| 16 | lookup-urile de Deconturi comparate cu productia | comparare de date | mai tarziu (comparare de randuri, nu de obiecte) |
| 17 | Document Number Category | script de date + verificare | **da** (pas in pachet) |

Scripturile din `SCRIPT-VIEWURI/` (tabele `...ROM` + view-uri multilingve +
triggere INSTEAD OF) si cele din `mig tranzactii one time for a new db/` sunt
transformari punctuale de schema / date. Pentru GMotion sunt **pasi de pachet**,
nu logica de inteles.

## 2. Miezul: pasul 14, facut azi de mana

Scriptul `comparatie baze de date.sql` face, cu date scrise de mana in el:

1. pe productie (MARTOR): numara obiectele pe zi de `modify_date`; zilele cu
   sute de obiecte sunt **instalari** (deployer, upgrade-uri vechi). Le exclude
   ca intervale scrise de mana (`not between '2010-10-22 15:07:15' and ...`).
   Ce ramane = **obiecte modificate de client / de consultanti** (custom), in
   `_ObiecteModiff`. Exclude si replicarea (`%syncobj%`, `%SYNC_HO_TO%`);
2. pe UPGRADE: obiectele cu `modify_date` in ziua upgrade-ului, in
   `_ObjModiff_Upgrade`;
3. intersectia, confirmata in `InstallationDataDDLEvents` cu
   `ProgramName = 'CharismaDatabaseDeployer'`: **obiecte custom suprascrise de
   deployer** — personalizari pierdute, de refacut peste versiunea noua;
4. fiecare se deschide in Araxis Merge: MARTOR vs UPGRADE, si se reface
   personalizarea in noua versiune.

Ce e fragil: datele sunt copiate de mana din rezultat in script (se vede
`'2023-03-29'` ramas de la alt client); tabele de lucru create in bazele
clientului (`_ObiecteModiff`, `_ObjModiff_Upgrade`); merge-ul se face intr-o
unealta externa si rezultatul nu se pastreaza nicaieri pentru productie.

Exemplul din arhiva (`postingsales_invoicedetail dupa upgrade.txt`) arata si
a doua categorie: un obiect custom **nesuprascris** care nu mai merge in
versiunea noua („nu mai avem voie sa avem inserturi din exec de proceduri").
Acela nu apare in intersectie; il prinde doar o verificare pe continut.

## 3. Ce poate face GMotion

### 3.1 Clasificarea obiectelor (inlocuieste pasii 14.1-14.3)

Pentru fiecare obiect din MARTOR si UPGRADE:

| Clasa | Regula | Ce faci |
|---|---|---|
| **standard** | ultima modificare in MARTOR cade intr-un val de instalare | nimic |
| **custom pastrat** | custom in MARTOR, neatins de deployer, text identic in UPGRADE | de verificat ca merge pe schema noua |
| **custom suprascris** | custom in MARTOR, rescris de deployer in UPGRADE | **conflict**: merge MARTOR -> UPGRADE |
| **custom sters** | custom in MARTOR, lipseste din UPGRADE | decizie: se readuce sau nu |
| **nou in versiune** | lipseste din MARTOR, exista in UPGRADE | informativ |
| **standard schimbat** | standard in MARTOR, rescris de deployer | informativ (asta e upgrade-ul) |

„Val de instalare" se detecteaza, nu se scrie de mana: obiectele sortate dupa
`modify_date`; un val = cel putin N obiecte (implicit 50) cu goluri sub G
secunde (implicit 120) intre ele. Pragurile se pot schimba si apar in raport.
Cand exista `InstallationDataDDLEvents`, ea bate euristica: un obiect atins de
un `ProgramName` care nu e deployer-ul e custom, oricat de mare ar fi valul.

Logica e pura (date + praguri -> clase) si sta in modul, testata pe date
construite de mana. Citirea datelor noi (`create_date`, `modify_date`,
evenimentele DDL, versiunea din `InstallationDataProperties`) e in `db`.

### 3.2 Merge-ul conflictelor (inlocuieste Araxis, pasul 14.4)

Exista deja: `diff-obiecte` cu Before = MARTOR, After = UPGRADE, editorul
cu aplicare pe blocuri, Ctrl+Z, deploy cu garda si revenire. Modulul `upgrade`
da doar **lista de lucru** (conflictele, in ordine) si spune pentru fiecare de
ce e acolo. Nu e un al doilea editor.

Constrangere de arhitectura: un modul nu depinde de alt modul. Lista de lucru
din `upgrade` ajunge in `diff-obiecte` prin `app` / `cli` (un filtru de nume),
nu printr-un import. Daca se dovedeste ca trebuie mai mult, acel ceva urca in
platforma — exact testul contractului de modul pe care l-a cerut etapa 8.

### 3.3 Pachetul pentru productie (pasii 6-8, 13, 15, 17 si rezultatul merge-ului)

Ghidul cere „salvam toate modificarile ca sa le refacem repede pe productie".
Un **pachet** = un director cu pasi numerotati, fiecare un `.sql`:

```
01-dezactiveaza-triggere.sql
   (deployer-ul, extern: pasul e o nota in manifest, nu un script)
02-activeaza-triggere.sql
03-ordine-triggere.sql
04-obiecte-custom-refacute.sql     <- iesirea merge-ului, din deploy-ul existent
05-update-attribute.sql
...
manifest.json                      <- ordinea, amprentele, baza pe care s-au probat
```

Pasii de date (scripturile clientului) se adauga in pachet ca fisiere; GMotion
nu le intelege, doar le ordoneaza, le amprenteaza si le ruleaza cu oprire la
prima eroare. Pentru oprirea intre batch-uri e aceeasi problema ca F-D7
(`@@ERROR` dupa `GO`), inca nedovedita pe server real.

### 3.4 Verificarile (pasii 3, 4, 8, 9, 11, 13)

Un raport „gata de upgrade / gata de productie", fiecare rand cu stare si cod:

- colatia serverului si a bazei = `SQL_Latin1_General_CP1_CS_AS`;
- MARTOR si UPGRADE exista pe acelasi server;
- versiunea CORE din fiecare baza (`InstallationDataProperties`) — raspunde si
  la „nu stiu care e ultima versiune": GMotion arata ce versiune are fiecare;
- triggerele de pe `Document` / `DocumentDetail` sunt active (dupa pasul 8);
- ordinea triggerelor din `11_trigger_order` e aplicata (`sys.trigger_events.is_first`);
- extended property `LicensingServer` exista si are forma `host:15151`;
- porturile raspund (TCP; UDP 1434 prin descoperirea de instante existenta).

Verificarea porturilor e retea fara SQL: sta in `platforma`, nu in `db`.

## 4. Ce nu face

- nu instaleaza nimic si nu ruleaza deployer-ul, installer-ul sau tool-ul de
  migrare a tranzactiilor;
- nu emite licente;
- nu compara date (lookup-uri de deconturi) in prima varianta;
- nu creeaza tabele de lucru in bazele clientului — tot ce azi sta in
  `_ObiecteModiff` sta in sesiunea GMotion.

## 5. Ordinea propusa

| Etapa | Continut | De ce in ordinea asta |
|---|---|---|
| A | `db`: `modify_date` / `create_date` pe `Obiect`, evenimente DDL, versiune, colatie; instantaneu v2 (v1 se citeste in continuare) | fara date nu exista modul; si e partea care atinge contractul |
| B | `module/upgrade`: clasificarea + raportul, in `cli` (`gmotion upgrade analiza`) cu `--json` si CSV | miezul; testabil complet pe fixture |
| C | lista de lucru -> `diff-obiecte` (filtrul in `app` si `cli`) | inlocuieste Araxis; refoloseste editorul |
| D | pachetul pentru productie + verificarile | verificarile facute in etapa 38 (`gmotion upgrade verifica`); pachetul depinde de proba F-D7 |
| E | ecranul din fereastra, dupa macheta | ultimul, ca la modulul 1 |

## 6. Intrebari deschise pentru Mihai

1. `InstallationDataDDLEvents`: ce coloane are (cel putin `ObjectName`,
   `ProgramName`, si o data?) si exista pe toate versiunile CORE? Un
   instantaneu de pe o baza reala raspunde.
2. `InstallationDataProperties`: in ce cheie sta versiunea CORE?
3. Pragurile valului (50 de obiecte, 2 minute) — par rezonabile fata de ce se
   vede in script (valuri de 6-30 de secunde)?
4. Lookup-urile de Deconturi: ce tabele? (pentru o etapa ulterioara)
