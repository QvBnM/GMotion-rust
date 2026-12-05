# Zone pe o bara de stare laterala

Macheta pentru regandirea navigarii: **meniul de pe cer dispare**, iar
aplicatia se deschide direct, cu o bara laterala care e si navigare si stare.
Inlocuieste `../meniu-previzualizare/` si `../tema-spatiala/` la partea de
meniu; pornirea ramane, dar refacuta.

Fisierul: `zone.html`. Se deschide direct in browser, nu are nevoie de nimic.

## Cele doua lumi, despartite anume

| | Fundal | Unde |
|---|---|---|
| Pornire | cerul: praf, sfera, marca | numai la pornire |
| Aplicatie | material sculptat, fara fundal decorativ | tot restul |

Regula din 2026-11-27 („fara fundal decorativ pe ecranele de lucru") ramane
intreaga. Cerul moare la capatul pornirii si nu mai revine. Singura urma care
trece dincolo e sfera.

## Sfera: un singur motor, doua marimi

Geometria e cea din macheta logoului: dualul unui icosaedru subdivizat de trei
ori, adica **92 de celule hexagonale si pentagonale adevarate**, cu colturile
si nodurile lor luminoase, inelele de energie de pe buzele fisurii, arcurile de
plasma dintre jumatati si nucleul de magma. Nu o versiune simplificata.

`Sfera` e o clasa cu doua instante: una in pornire, una in capul barii.
Aceeasi geometrie, acelasi desen. La marime mica se taie numai ce nu se poate
vedea (jetoanele T-SQL care orbiteaza, raza scanerului, cioburile din fisura)
— nu forma. Daca apare a doua sfera, e bug-ul din v3.4 mutat in desen.

La fel si lockup-ul: `<g(sfera)Motion/>` e o singura structura, clasa `.lk`,
din care deriva tot prin `--word`. In pornire `--word` e mare; in capul barii
e 31 px; cand bara se ingusteaza, textul dispare si ramane sfera, la 36 px.
Asa, la capatul pornirii, lockup-ul mare **se micsoreaza exact peste cel din
bara** — nu dispare unul si apare altul.

## Sfera e indicatorul de stare

**Sfera e bara de incarcare**: la pornire se aduna
din praf, celula cu celula, si cat s-a strans din ea arata cat s-a terminat
din pasi. Nu mai exista nicio alta bara sau inel. La final coboara in capul
barii, unde ramane:

## Coregrafia intrarii: intai nucleul, apoi rotatia, apoi carcasa

Sfera nu mai apare dintr-o bucata (Mihai, 2026-12-05). Progresul `asamblare`
e impartit in trei ferestre care se suprapun:

| progres | ce se intampla |
|---|---|
| 0.01 - 0.30 | se naste **nucleul**: reactorul-octaedru se deseneaza muchie cu muchie, apoi se aprinde magma in jurul lui. Nicio celula de carcasa, niciun inel |
| 0.26 - 0.50 | nucleul **prinde sa se invarta**; odata cu rotatia apar inelele ecuatoriale |
| 0.38 - 1.00 | **carcasa** se trage in jur: celulele vin din departare, fiecare cu intarzierea ei |

Haloul se strange in jurul nucleului cat timp acesta se naste. Fara asta era o
ceata lata peste un cristal mic si nu se vedea ce se construieste.

Sfera de la intrare e si mai mare: `--bila` o duce de la 0.68 la 1.12 din
marimea cuvantului, iar distanta dintre `g`, sfera si `Motion` creste la 0.13.
La 1.38 sfera inghitea litera `g`, deci nu mai mult de atat. In bara `--bila`
ramane 0.68.

Ritmul intrarii sta intr-un singur obiect, `RITM` din `zone.html`: marca,
lista de pasi, cat sta un pas, zborul stelei, respiroul de dinainte de
trecerea in aplicatie. Prima varianta trecea in 2.8 secunde si nu se vedea
nici sfera adunandu-se, nici pasii citindu-se; acum intrarea tine ~4.8
secunde (Mihai, 2026-12-04). Orice tasta sau clic sare peste ea.


- emisfera aurie aprinsa = **Before** conectat;
- emisfera turcoaz aprinsa = **After** conectat;
- amandoua stinse = nu esti conectat nicaieri.

Nucleul nu se opreste odata cu ecranul de incarcare: respira din doua batai
suprapuse, punctul fierbinte se plimba, iar cateva vine de magma se rotesc
prin el. La marimea din bara sunt 3 vine in loc de 5, restul ar fi mazga
(Mihai, 2026-12-05).

In mijloc sta **reactorul**: un octaedru de cristal care se roteste invers
fata de carcasa, vazut prin fisura, cu jetoanele T-SQL care ii dau ocol. E
raza lui 0.46 din raza sferei, deci mai mare decat bila de magma - la 0.285
muchiile se spalau in albul din centru si nu se vedea nimic. Sub 40 px nu se
mai deseneaza deloc: in bara ar fi patru pixeli de mazga, deci acolo ramane
doar magma.

Acelasi lucru il spune si iconul randului `Conexiuni`: cele doua cercuri ale
lui sunt Before si After, si se coloreaza cand partea lor e conectata. Asa
starea se vede si cand bara e ingusta, fara niciun text.

## Bara: lata, ingusta, si lata la hover

Cand apesi `Compara`, sfera din bara e lovita: nucleul se aprinde, se incinge
si se raceste in ~3 s. Nu e decor — spune ca a inceput citirea.

- **prima deschidere**: lata (252 px), cu numele zonelor si, sub `Conexiuni`,
  cele doua baze;
- **cum intri in alt modul**: se ingusteaza la 64 px, numai iconite;
- **hover**: se desfasoara **peste** continut (nu il impinge), cu o umbra
  deasupra lui. Continutul nu se misca niciodata;
- butonul din capul barii o tine lata, daca asa vrei.

**Apasarea pe bara stransa o deschide, oriunde ar cadea** - si pe o icoana.
Abia a doua apasare alege zona. Inainte comuta, si atunci se intampla doua
lucruri urate: cu mouse-ul hover-ul o deschidea, iar clicul o inchidea inapoi;
pe ecran tactil hover-ul emulat facea acelasi lucru, deci parea ca uneori nu
se deschide. Acum hover-ul e taiat 900 ms dupa orice atingere, iar inchiderea
se face din umbra, din `Esc`, alegand o zona, sau din butonul din cap
(Mihai, 2026-12-05).

## Zonele

```
Lucru      Conexiuni            (starea Before / After dedesubt)
           Comparare obiecte
           Comparare offline
In curand  Kit SQL pe baza      -> ecran "ce va face"
           Analiza initiala     -> ecran "ce va face"
jos        Configurare
           Ajutor          F1
           [Intunecat|Luminos] [RO|EN]
```

Nu exista zona `Sesiuni`: sesiunile stau in `Comparare obiecte`, pentru ca
acolo le folosesti.

## Fluxul

1. `Conexiuni` — Before si After, separat; ce e conectat se vede in bara.
2. `Comparare obiecte` — arata perechea din Conexiuni, tipurile de obiecte si
   butonul `Compara`. Dedesubt, sesiunile salvate: una se poate relua, si
   randul spune cand ceva validat s-a schimbat intre timp pe server.
3. `Comparare offline` — doua casete Before / After care accepta text lipit,
   un fisier `.sql`, sau un instantaneu `.json` facut cu `gmotion instantaneu`.
   Nu are nevoie de conexiune; iese in acelasi ecran de comparare.
4. `Compara` -> ecranul de progres (in macheta tine 2,2 s) -> **rezultatul**.

## Ecranul de rezultat: alaturat si unificat

Ecranul vechi de comparare avea propriul antet, cu marca, `Lista Esc`, tema si
limba. Acum bara le tine pe toate, deci antetul a ramas cu ce e al obiectului:
numele, `+12 -5`, navigarea prin blocuri, `Alaturat | Unificat`, `Ascunde
identicul`, `Revizuit`. Butonul cu trei linii din stanga capului ascunde si
aduce inapoi lista de obiecte; `Esc` face acelasi lucru.

Trei coloane, de la stanga la dreapta: bara (stransa, 64 px), lista de obiecte
(262 px, cu cautare si filtre), si lucrul propriu-zis — taburi, capul
obiectului, cele doua panouri.

**Categoria de bug a acestui ecran e alinierea.** Doua coloane de cod trebuie
sa ramana linie-cu-linie chiar cand una are hasura in locul celeilalte. De aia:

- benzile de bloc au **inaltime fixa** si nu curg pe doua randuri. La 1024 px
  banda din Before se rupea in doua si muta tot restul coloanei cu un rand;
- cand o parte are o banda si cealalta nu, partea fara primeste o **banda
  goala** de aceeasi inaltime, hasurata;
- panourile se **deruleaza impreuna**, pe verticala si pe orizontala.

**Unificat** e aceeasi diferenta pe o singura coloana, cu numerele din ambele
parti si semnele `-` / `+`. Sub 980 px e singura vedere: doua coloane puse una
sub alta nu mai sunt o comparatie, ci doua liste. Acolo segmentul
`Alaturat | Unificat` dispare, fiindca nu mai e de ales.

Sub 1100 px lista de obiecte nu mai incape alaturi, si butonul din cap o aduce
**peste** cod, cu umbra. Capul pierde pe rand, pe masura ce se stramteaza:
intai explicatia (`difera in cod si comentarii`), apoi scurtaturile de pe
butoane, apoi butoanele secundare.

`In plan`, `Deploy` si `Rupe liniile` din macheta veche nu sunt inca aici: isi
au locul intr-un meniu `Actiuni`, care se face la etapa de deploy.

## Fundalul de la pornire: cinci incercari, una pastrata

**In macheta a ramas una singura: `panglici`.** Celelalte patru au fost
incercate si scoase din cod, ca sa nu existe doua motoare de fundal; raman aici
ca sa se stie ce s-a cantarit, impreuna cu capturile `capturi/fundal-*.png`.

Varianta aleasa e `panglici`, dupa referinta trimisa de Mihai (2026-12-05):
**fara praf, fara zgomot, numai geometrie**.

| | Ce e | De ce |
|---|---|---|
| `panglici` | **ales.** Doua manunchiuri de cate 11 fire parametrice care curg peste ecran, sus si jos, cu degrade de la chihlimbar (Before) prin verde spre turcoaz (After) | exact referinta ceruta; vectorial, calm, lasa centrul liber |
| `vector` | *scos.* Inele concentrice in jurul sferei, taiate pe diagonala ei. Jumatatea de sus e chihlimbar (Before), cea de jos turcoaz (After), si cele doua jumatati sunt **decalate** una fata de alta. Repere scurte pe inele, ca pe un instrument de masura. Decalajul respira incet. | vectorial si abstract; fundalul e el insusi un diff - aceeasi structura, mutata |
| `praf` | *scos.* varianta de pana acum: doua benzi de praf cosmic, stele care clipesc | frumoasa, dar e zgomot, si nu spune nimic despre aplicatie |
| `maluri` | *scos.* fara stele: campul e taiat pe **aceeasi diagonala ca fisura sferei**, chihlimbar deasupra (Before), turcoaz dedesubt (After), cu o cusatura de lumina pe taietura | fundalul spune chiar teza produsului: doua stari si cusatura dintre ele |
| `plasa` | *scos.* noduri legate intre ele, chihlimbar deasupra taieturii, turcoaz dedesubt | trimite la „3.617 obiecte", dar seamana cu orice fundal de particule |
| `cod` | *scos.* coloane de T-SQL foarte stins, care curg in jos | e materia aplicatiei, dar intra in concurenta cu lista de pasi si aduce prea tare a Matrix |

Trei capcane gasite aici:

1. La `maluri`, cusatura era o linie de 1 px dusa dintr-un colt in altul si se
   citea ca o zgarietura pe ecran, nu ca o intentie. Acum e o banda moale care
   se stingea spre margini inainte sa fie scoasa.
2. La `vector`, decalajul dintre maluri era de 9 px: arcele pareau continue si
   nu se mai intelegea de ce exista taietura. Acum e 26 px.
3. Tot la `vector`, pe telefon ieseau putine inele groase care concurau cu
   lista de pasi. Pasul dintre inele si taria lor se scaleaza acum cu ecranul.

## Capturi

| Fisier | Ce arata |
|---|---|
| `capturi/intrare-aduna.png` | pornirea: sfera se strange din praf |
| `capturi/intrare-pasi.png` | pornirea: marca intreaga, pasii cu durata lor |
| `capturi/intrare-aprindere.png` | steaua a lovit litera: aprinderea de final |
| `capturi/conexiuni-lat.png` | prima deschidere, bara lata |
| `capturi/comparare.png` | bara ingustata, ecranul de comparare |
| `capturi/comparare-hover.png` | bara desfasurata la hover, peste continut |
| `capturi/offline.png` | comparare fara baza |
| `capturi/progres.png` | compararea in curs |
| `capturi/rezultat.png` | rezultatul, alaturat, 1440x900 |
| `capturi/rezultat-unificat.png` | acelasi obiect, vederea unificata |
| `capturi/rezultat-1280.png` | la 1280: capul pierde explicatia |
| `capturi/rezultat-1024.png` | la 1024: lista iese, butoanele secundare ies |
| `capturi/rezultat-telefon.png` | pe telefon: numai unificat |
| `capturi/curand-kit.png` | un modul care nu e gata |
| `capturi/*-1024.png` | aceleasi, la 1024x768 |
| `capturi/*-telefon.png` | aceleasi, la 390x844 |

## Ferestre inguste

Bara nu poate sta lata pe orice latime, deci nu o face:

- sub **1120 px** ramane ingusta oricum, si se desfasoara doar peste continut;
- sub **1000 px** ecranele trec pe o singura coloana;
- sub **760 px** bara se subtiaza la 54 px, campurile se asaza unul sub altul,
  iar tabelele isi primesc propria derulare pe orizontala.

Pe ecran fara mouse (atingere) bara **nu** se mai desfasoara singura: o deschizi
apasand pe sfera din capul ei, si se inchide cand alegi o zona sau cand apesi
in afara. Altfel, la prima atingere s-ar deschide peste tot ce vrei sa apesi.

Se refac cu Playwright; vezi `unelte/` dupa ce macheta e aprobata.

## Doua capcane gasite la machetare

1. **Perspectiva se plafoneaza.** La pornire celulele vin de departe; cu
   `z` mare, numitorul perspectivei trece prin zero si poligonul se intoarce
   pe dos, intins cat ecranul. Se vedeau placi uriase in primele 700 ms.
2. **Celula se departeaza ca un corp rigid.** Daca scalezi si colturile fata
   de centrul sferei, celula nu pleaca departe, ci se umfla. Centrul se
   muta, poligonul se micsoreaza.

Amandoua se transfera in Rust odata cu desenul.

## Ce e inca de machetat

Un singur lucru a ramas in forma veche: **antetul ecranelor de lucru**
(lista si editorul). Cu bara laterala, marca si butonul `Lista Esc` din
`../meniu-previzualizare/proiect/Ecran-Comparare.dc.html` se dubleaza cu ea.

## Ce nu e adevarat in macheta

- sfera din capul barii si cea din pornire sunt **aceeasi clasa**, la alta
  marime: daca una se schimba, se schimba amandoua;
- duratele pasilor de pornire sunt de machetare; in aplicatie se scriu cele
  masurate, cum se scriu si acum;
- cifrele sesiunilor si numele bazelor sunt inventate;
- culorile vin din `rust/fereastra/src/jetoane.rs`, paleta `INTUNECAT`, copiate
  de mana. Daca paleta se schimba, se schimba si aici, in acelasi commit.
