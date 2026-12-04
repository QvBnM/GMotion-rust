# Meniul principal: bara de optiuni + previzualizarea ecranului

Macheta aprobata pe 2026-12-04 pentru meniul din etapa 34. Inlocuieste
aranjarea din `../tema-spatiala/`: acolo meniul era o lista centrata pe cer,
aici cerul ramane, dar ecranul care se deschide se vede inainte sa-l deschizi.

Decizia si motivele: `JURNAL.md`, 2026-12-04.

## Trei zone

1. **Lista**, pe toata inaltimea, la stanga. Varianta „compacta": un rand per
   optiune (cifra, titlu, insigna de stare), iar cea aleasa se desfasoara cu
   descrierea si butonul `Deschide`. Celelalte raman randuri.
2. **Marca**, banda de sus din panoul din dreapta, ancorata sus, nu centrata.
   Lockup-ul `<g(sfera)Motion/>` cu tagline-ul dedesubt.
3. **Previzualizarea**, dedesubt: **chiar ecranul de comparare**, nu o schita a
   lui. Ecranul (1440x900) e randat intreg si micsorat in rama, cu praful
   stelar trecand peste el: se intelege ce se deschide, fara sa se citeasca.

Cerul (campul de praf copt, boabele animate, steaua care aprinde sfera) e
portat din `../tema-spatiala/pornire-si-meniu.html`, aceeasi forma aprobata la
2026-11-28.

## Un singur ecran, nu doua

Previzualizarea din meniu **importa** `Ecran-Comparare`, nu o copie a lui.
Daca ecranul se schimba, se schimba si previzualizarea. La fel marca:
`Marca` e o componenta folosita si in meniu si in bara ecranelor de lucru, iar
sfera e `Sfera`, o singura data. Doua machete ale aceluiasi lucru sunt exact
bug-ul din v3.4, mutat in desen.

## Ecranul de comparare din macheta

E refacut dupa interfata de azi (`rust/fereastra/ui/editor.slint`), nu inventat:
bara de sus (marca, `Lista Esc`, `Ctrl K/J`, perechea Before/After, progresul
revizuirii, `In plan`, `Deploy`, tema, limba), banda de taburi, antetul
obiectului (`+12 -5`, `difera in`, navigarea `2 / 4`, `Alaturat | Unificat`,
`Ascunde identicul`, `Rupe liniile`, `Actiuni`), doua panouri cu capete
(`doar citire` / `editabil`), benzile de bloc, randurile fantoma hasurate,
sageata din jgheab si bara de taste.

Cotele sunt cele reale: fereastra 1440x900, rand 22 px, jgheab 44 px, bara de
sus 56 px, bara de jos 26 px.

**Culorile nu sunt scrise de mana**: ambele palete din
`rust/fereastra/src/jetoane.rs` (`INTUNECAT` si `LUMINOS`) sunt jetoane CSS in
`Ecran-Comparare.dc.html`, iar comutatorul `Ecran > tema` le schimba. Daca
paleta din Rust se schimba, se schimba si aici, de mana, in acelasi commit.

Procedurile comparate sunt inventate (`dbo.Factura_Validare`: plafonul fix
devine parametru citit din `dbo.Parametru`, plus o verificare noua), alese ca
sa iasa in evidenta cele trei feluri de bloc: modificat, doar in Before, doar
in After.

## Redimensionarea

Fereastra nu are latime fixa, deci macheta nu are nici ea:

- panoul listei `flex: 0 1 360px`, intre 248 si 430 px; fara `flex-wrap`, ca
  sa nu cada coloana din dreapta sub lista la fereastra ingusta;
- banda marcii `clamp(132px, 26%, 230px)`, paddingurile in `clamp`;
- previzualizarea e o rama cu `aspect-ratio: 1440 / 900`, iar ecranul din ea e
  scalat din JS la fiecare redimensionare (`potrivesteMini`, legat la un
  `ResizeObserver` care recalculeaza si campul de praf).

Probat la 1440x900 si la 1024x768 (minimul din auditul 2026-11-23).

## Capturi

| Fisier | Ce arata | Pereche |
|---|---|---|
| `capturi/meniu-1440x900.png` | macheta, meniul intreg | `aplicatie-meniu-1440x900.png` |
| `capturi/meniu-1024x768.png` | macheta la rezolutia minima | `aplicatie-meniu-1024x768.png` |
| `capturi/aplicatie-meniu-1440x900.png` | **aplicatia**, acelasi meniu | |
| `capturi/aplicatie-meniu-1024x768.png` | **aplicatia** la 1024x768 | |
| `capturi/comparare-intunecat-1440x900.png` | ecranul de comparare, tema intunecata | |
| `capturi/comparare-luminos-1440x900.png` | acelasi ecran, tema luminoasa | |

Capturile aplicatiei se refac din `rust/`:

```
cargo run --profile proba -p gmotion-app --example captura_meniu -- <director> \
    [--latime 1024 --inaltime 768]
```

## Cum se deschide

`proiect/` e continutul unei panze Design de pe claude.ai; fisierele `.dc.html`
cer `support.js` din tipul de artefact, deci **nu se deschid cu dublu clic in
browser**. Se deschid in panza:
<https://claude.ai/artifact/LBeYnJf8c8FmwVk2gMLG3g>

Planse secundare, pastrate pentru ce s-a ales si de ce: `Lista-variante`
(cinci variante de lista, s-a ales „compacta"), `Marca-variante` (cinci, s-a
ales lockup-ul centrat, ancorat sus), `Previzualizare-variante`,
`Animatie-deschidere` (cadrele si timpii deschiderii), `Varianta-B` (marca
plutind peste previzualizare, fara linie de taiere).

Fonturile: macheta foloseste Outfit / Inter / JetBrains Mono, fiindca Geist si
Geist Mono (cele din aplicatie) nu sunt pe Google Fonts. Diferenta se vede la
litere, nu la cote.

## ABANDONAT pe 2026-12-04, seara

**Macheta asta nu mai e tinta.** Mihai, vazand-o in aplicatie: „nu mi place,
vreau sa-l facem mic, renuntam la preview". Meniul e acum o singura coloana
ingusta pe mijloc: marca sus cu animatia ei, categoriile dedesubt, atat.
Previzualizarea (si PNG-ul randat, si `unelte/previzualizare-meniu.sh`) a fost
scoasa. Fisierul ramane ca sa se vada ce s-a incercat si de ce s-a renuntat.

Ce s-a pastrat din ea: lista compacta cu randul ales desfasurat, marca
`<g(sfera)Motion/>` si cotele textelor.

Ce urmeaza in loc de previzualizare: categoriile raman la indemana dupa ce
intri in aplicatie, ca o bara laterala ingusta, ca in Opera.

## Ce era facut in aplicatie (pana la abandonare)

`rust/fereastra/ui/meniu.slint` e refacut dupa macheta: cele trei zone, lista
compacta care se desfasoara pe alegerea curenta, marca ancorata sus si
previzualizarea cu rama in raportul 1440x900. Latimile sunt in `min`/`max`,
deci meniul tine si la 1024x768.

**Previzualizarea e un PNG randat din acelasi editor**, nu ecranul desenat
viu. Slint nu poate desena o componenta la scara intr-un dreptunghi, iar
aplicatia nu poate porni a doua platforma ca sa randeze singura (vezi
`unelte/previzualizare-meniu.sh`). Imaginea sta in
`rust/fereastra/imagini/previzualizare-comparare.png` si **se regenereaza in
acelasi commit cu orice schimbare a editorului** — altfel meniul arata un
ecran care nu mai exista. Deocamdata nimic nu verifica asta automat.

## Ce nu e inca facut

- marca din bara ecranelor de lucru (acolo e inca `g.motion`);
- tagline-ul de sub marca in meniu (`BEFORE // T-SQL DIFF ENGINE // AFTER`);
- praful stelar nu trece peste previzualizare, doar se vede prin ea
  (previzualizarea e la 92% opacitate);
- randul desfasurat arata descrierea scurta, nu explicatia lunga din macheta.
