# Logo D: intro-ul si marca din bara laterala

Machetele alese de Mihai pe 2026-12-08, dupa o zi de iteratii pe logo (variantele
A-D, fundaluri, formatul textului). Ramane **numai varianta D**. Fisierele se
deschid direct in browser, nu au nevoie de nimic (fonturile si capturile sunt
incluse in ele).

| Fisier | Ce arata |
|---|---|
| `intro.html` | animatia de pornire, de la cerul gol la aplicatie (15,4 s) |
| `bara-laterala.html` | capul barii laterale: lata, stransa, intunecat, luminos |
| `capturi/` | cadre din cele doua, ca referinta fixa pentru capturile aplicatiei |

## Intro-ul (varianta D)

1. Fundalul „abstract": circuite abia vizibile, care se aprind spre glob.
2. Se formeaza globul (faguri pe doua emisfere, chihlimbar sus = Before,
   turcoaz jos = After), cu nucleul (cristal octaedric) si trei electroni.
3. Textul se scrie ca diff pe caractere din biti („carbiti"): `g motion`
   devine `gMotion`; literele sterse cad ca ploaie de biti.
4. Globul se desface in biti; bitii curg ca ploaie in locul lui `M` si in
   locul punctului. Din ploaie apar `M`-ul si **o sfera noua** (icosfera fina,
   gradient chihlimbar -> turcoaz, un singur inel): forma mai buna.
   Nucleul ramane pe loc, viu: rafale de rotire, rasturnari peste cap,
   acalmii; electronii accelereaza cand e agitat.
5. Tot logo-ul se strange in **dala**, la proportiile din bara.
6. Dupa incarcare, logo-ul se strange in el insusi pana la un punct de lumina
   si dispare. Ecranul aplicatiei apare pe loc, **fara tranzitie**, iar logo-ul
   iese (creste dintr-un punct, cu un mic recul) din cadranul lui din capul
   barii. Butoanele „final: bara lata / bara stransa" arata ambele cazuri.

## Marca din bara

- **Dala**: tot logo-ul sta pe o dala bleumarin si se deseneaza mereu ca pe
  intunecat, **in ambele teme** (pe alb, lumina adunata nu se vede; Mihai a
  ales dala dintre patru idei). Pe intunecat dala e mai adanca decat bara si
  are un contur fin.
- **Lata**: nucleul cu electronii, apoi `g`, sfera noua, `Motion` (litere de
  18 px). Dala 38 px inaltime, colturi 9 px.
- **Stransa**: doar nucleul, pe o dala de 38 x 38, in acelasi loc ca in bara
  lata: la ingustare dispare textul, nucleul nu se misca.
- **Miscarea**: in macheta e vie tot timpul; in aplicatie, **doar la hover**
  (Mihai, 2026-12-08: in repaus nu costa nimic pe RDP).

## Masuri (bara lata, 252 px)

| Element | Valoare |
|---|---|
| dala | x 12 -> capatul lui `Motion` + 11, y 13 -> 51, raza 9 |
| nucleul | centru (31, 32), raza 8,3; orbitele la 1,8 x raza |
| `g` | x 50, font mono 500, 18 px, chihlimbar |
| sfera noua | raza 0,42 x font, inelul la 1,22 x raza |
| `Motion` | dupa sfera + 4 px, culoarea textului de pe intunecat |
| bara stransa | dala 13 -> 51 pe ambele axe, nucleul in (32, 32) |
