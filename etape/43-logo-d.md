# Etapa 43 — Logo D: marca din bara si intro-ul (2026-12-08)

**Stare:** AMANATA
**Amanata:** pasul 1 (bara) asteapta „da"-ul lui Mihai pe capturi, pasul 2 (intro-ul) neinceput; lucrul s-a mutat inapoi pe redesign-ul A (etapa 42), la cererea lui Mihai din 2026-12-09. Se reporneste cu raspunsul pe capturile barii.
**Branch:** claude/admiring-mccarthy-o6s86e
**Deschisa:** 2026-12-08 · **Incheiata:** —

## Scop

Aplicatia are logo-ul D ales de Mihai: in capul barii laterale, dala cu
nucleul viu si `g◉Motion` (bara stransa: doar nucleul), iar intro-ul de pornire
este animatia D, terminata cu implozia logo-ului si iesirea lui in cadranul
barii. Machetele: `cercetare/machete/logo-d/` (README-ul are masurile).

## Criterii de terminare

**Bara (pasul 1)**

- [ ] bara lata: dala bleumarin cu nucleul (cristal + trei electroni), `g`,
      sfera noua (icosfera, un inel) si `Motion`, la masurile din README;
      aceeasi dala in ambele teme.
- [ ] bara stransa: doar nucleul, pe dala de 38 x 38, in acelasi loc ca in
      bara lata.
- [ ] in repaus nu se redeseneaza nimic (nucleul e o imagine fixa); la hover
      peste dala nucleul se misca viu (rotiri, rasturnari, acalmii), iar dupa
      ce iese mouse-ul ceasul nu mai e cerut. Un test o pazeste.
- [ ] nucleul si sfera noua se deseneaza intr-un singur loc in Rust, folosit
      si de bara si de intro (un singur motor de desen al marcii).
- [ ] capturi 1440 x 900, lata si stransa, ambele teme, langa
      `capturi/bara-laterala.png`; „da"-ul lui Mihai pe perechi.

**Intro-ul (pasul 2)** — criteriile de detaliu se scriu cand se incepe pasul.

- [ ] animatia D (pasii 1-6 din README), sarita cu orice tasta sau clic.
- [ ] finalul: implozie, ecranul aplicatiei fara tranzitie, logo-ul iese in
      cadranul barii (lata sau stransa, cum e bara).
- [ ] costul pe cadru masurat (software, 1920 x 1080) si notat aici.
- [ ] capturi ale cadrelor cheie langa `capturi/intro-cadre.png` si
      `capturi/fin-sheet.png`; „da"-ul lui Mihai.

**Comune**

- [ ] poarta verde: `unelte/verifica.sh`
- [ ] `STARE.md` actualizat
- [ ] `JURNAL.md` completat, daca s-a luat vreo decizie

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

## Ce a iesit altfel decat planul
