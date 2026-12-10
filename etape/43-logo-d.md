# Etapa 43 — Logo D: marca din bara si intro-ul (2026-12-08)

**Stare:** INCHEIATA
**Repornita:** 2026-12-09, dupa inchiderea etapei 42.
**Branch:** claude/admiring-mccarthy-o6s86e
**Deschisa:** 2026-12-08 · **Incheiata:** 2026-12-10

## Scop

Aplicatia are logo-ul D ales de Mihai: in capul barii laterale, dala cu
nucleul viu si `g◉Motion` (bara stransa: doar nucleul), iar intro-ul de pornire
este animatia D, terminata cu implozia logo-ului si iesirea lui in cadranul
barii. Machetele: `cercetare/machete/logo-d/` (README-ul are masurile).

## Criterii de terminare

**Bara (pasul 1)**

- [x] bara lata: dala bleumarin cu nucleul (cristal + trei electroni), `g`,
      sfera noua (icosfera, un inel) si `Motion`, la masurile din README;
      aceeasi dala in ambele teme.
- [x] bara stransa: doar nucleul, pe dala de 38 x 38, in acelasi loc ca in
      bara lata.
- [x] in repaus nu se redeseneaza nimic (nucleul e o imagine fixa); la hover
      peste dala nucleul se misca viu (rotiri, rasturnari, acalmii), iar dupa
      ce iese mouse-ul ceasul nu mai e cerut. Un test o pazeste.
- [x] nucleul si sfera noua se deseneaza intr-un singur loc in Rust, folosit
      si de bara si de intro (un singur motor de desen al marcii).
- [x] capturi 1440 x 900, lata si stransa, ambele teme, langa
      `capturi/bara-laterala.png` (`rust-bara-perechi.png`; restul ecranului
      e cel din etapa 42, macheta barii e mai veche); „da"-ul lui Mihai pe
      perechi (2026-12-10).

**Intro-ul (pasul 2)**

- [x] animatia D (pasii 1-6 din README) desenata in Rust dupa formulele
      machetei, cu textele in Slint prin `Texte` (RO si EN); orice tasta sau
      clic sare direct la iesirea in bara. Verificat pe cadre: perechi la 14
      timpi, macheta randata in Chromium langa `intro::cadru`.
- [x] finalul: implozia, apoi ecranul aplicatiei fara tranzitie la
      `T_APLICATIE`, iar logo-ul creste din dala barii (lata sau stransa, cum
      e bara) si se aseaza in ea la `T_GATA`.
- [x] costul pe cadru masurat (software, 1920 x 1080, 4 nuclee, `masura_cer`):
      imaginea ~23 ms medie (p95 38 ms), textele Slint ~3 ms, primul cadru
      ~100 ms (fondul, o data pe marime). Animatia merge pe ceas: pe o
      masina lenta sare cadre, nu incetineste.
- [x] capturi ale cadrelor cheie langa `capturi/intro-cadre.png` si
      `capturi/fin-sheet.png` (`rust-intro-perechi.png`,
      `rust-iesire-in-bara.png`); „da"-ul lui Mihai (2026-12-10).

**Comune**

- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. bara: desenul nucleului si al sferei noi in Rust, dala in `.slint`, hover-ul;
2. intro-ul: animatia D, apoi finalul in bara.

## Jurnal de lucru

- **2026-12-08** Deschisa. Machetele salvate in `cercetare/machete/logo-d/`.
  Alegerile lui Mihai: dala in ambele teme, nucleul viu doar la hover, intai
  bara, apoi intro-ul.

- **2026-12-08** Pasul 1 facut, asteapta „da"-ul: `fereastra::marca` (nucleul
  si sfera noua in pixeli, 0,5 ms un nucleu de 114 px), dala in capul barii,
  `gmotion_app::marca_bara` (ceasul nucleului doar la hover, test pe el;
  `hover_pe_dala_marcii_porneste_si_opreste_nucleul` vazut cazand fara
  `changed hover-marca`). Doua lucruri iesite pe drum: imaginile desenate mai
  mari si micsorate de Slint ieseau granulate, deci se deseneaza la marimea
  fizica exacta (`MarcaBara::scara`); si nucleul a preluat rolul sferei vechi
  de indicator al conexiunilor (jumatatea neconectata isi pierde culoarea).

- **2026-12-09** Pasul 2 facut, asteapta „da"-ul: `fereastra::intro` (portul
  machetei), `fereastra::glife` (literele logo-ului), intrarea in `.slint`
  redusa la imagine plus texte, ceasul intro-ului in `app` (16 ms; aplicatia
  la `T_APLICATIE`, iesirea in bara pana la `T_GATA`). Perechile au iesit
  aproape identice; singura greseala prinsa pe capturi a fost tagline-ul
  din Slint, intins pe toata latimea (`width: preferred-width` lipsea).

- **2026-12-10** „Da"-ul lui Mihai pe toate perechile (bara, intro, iesirea
  in bara). Incheiata. Ramane de vazut intro-ul viu pe Windows (curgerea la
  ~26 ms/cadru); nu era criteriu, e in `STARE.md`.

## Ce a iesit altfel decat planul

- **Intro-ul nu s-a facut in Slint, ci in Rust, cadru cu cadru.** Planul
  presupunea animatii Slint peste imaginile marcii; randarea software n-are
  rotiri, scalare si compunere aditiva, deci macheta nu se putea reproduce
  asa. Portul direct al canvas-ului a iesit aproape pixel cu pixel, cu pretul
  a ~26 ms pe cadru la 1920x1080 (vezi `JURNAL.md`, 2026-12-09).
- **Iesirea in bara e o imagine peste dala**, nu dala insasi crescand: tot din
  lipsa scalarii in Slint.
- **Literele logo-ului au cerut masti pregatite din TTF**
  (`unelte/glife-intro.py`), ca sa nu intre o dependinta de rasterizare.
- **Nucleul a devenit indicatorul conexiunilor** (pasul 1), rol pe care il
  avea sfera veche; neplanificat, dar firesc.
