# Etapa 34 — Tema spatiala: pornire, meniu, ecrane dedicate

**Stare:** INCHEIATA
**Branch:** claude/admiring-mccarthy-o6s86e
**Deschisa:** 2026-11-28 · **Incheiata:** 2026-12-05

## Scop

Aplicatia porneste cu intrarea `goMotion` si intra intr-un meniu din care se
alege una din cele patru directii; fiecare isi deschide ecranul ei. Pornirea
si meniul sunt pe tema spatiala; de la conectare incolo, materialul de azi.
Azi aplicatia porneste direct in conectare si nu exista meniu.

Decizia si limitele: `JURNAL.md`, 2026-11-28. Machetele:
`cercetare/machete/tema-spatiala/`.

## Criterii de terminare

- [x] **Masuratoarea, inainte de orice cod de desen.** `masura_ui` da costul
      pe cadru al cerului in trei variante: imagine coapta statica, imagine
      coapta cu deriva, desenat integral. Cifra intra in jurnalul de lucru si
      decide varianta. Fara cifra, nu se alege.
- [x] **Sfera:** se alege cadre pregenerate sau `SharedPixelBuffer`, cu
      motivul si cifra in `JURNAL.md`. O dependinta noua are intrare proprie.
- [x] Ecran nou `meniu` in `ECRANE` din `rust/fereastra/build_shell.rs`, cu
      `.slint`-ul lui si reexport in `fereastra.slint`.
- [x] Intrarea ruleaza o data pe sesiune si se sare cu orice tasta sau clic.
      **Schimbata fata de plan:** nu e un ecran nou, ci o stare a meniului
      (`intrare`) — motivul e in jurnalul de lucru de mai jos.
- [x] Cele patru categorii vin din `Registru` (`rust/platforma/src/modul.rs`),
      nu dintr-o lista scrisa de mana in interfata. `diff-obiecte` e singurul
      inregistrat; celelalte trei sunt declarate ca „in curand", intr-un loc
      unde se vede ca nu sunt module.
- [x] Fiecare categorie deschide un ecran al ei. Cele trei viitoare deschid un
      ecran propriu cu ramurile planificate si „in curand", nu un mesaj de
      eroare si nu nimic.
- [x] Taste: `1`-`4` si sagetile aleg, `Enter` deschide, `Esc` intoarce in
      meniu. Probate cu testele headless (`dispatch_event`), nu cu capturi:
      sub Xvfb tastele trimise cu XTest nu ajung in aplicatie.
- [x] Tot textul nou trece prin `fereastra::texte`, in romana si engleza.
- [x] Meniul si ecranul „in curand" raman intunecate si cu comutatorul de tema pe
      „luminos"; comutatorul isi pastreaza efectul de la conectare incolo.
- [x] Fara diacritice nicaieri, inclusiv in textele noi.
- [x] Se poate ajunge la orice din meniu si fara meniu: `cli` nu capata un pas
      in plus, iar aplicatia accepta o optiune care sare direct in comparare.
- [x] ~~**Meniul dupa macheta din 2026-12-04**~~ — **anulat in aceeasi zi**:
      macheta cu previzualizare nu i-a placut lui Mihai. Vezi criteriul de mai
      jos si `JURNAL.md`.
- [x] ~~**Meniul de pe tot ecranul**, in oricare din formele lui~~ —
      **anulat 2026-12-05**: Mihai a cerut sa renuntam la modelul de meniu si
      sa trecem pe zone intr-o bara laterala permanenta. Criteriile de mai jos
      care priveau meniul raman marcate, dar nu mai sunt tinta; vezi
      `JURNAL.md` 2026-12-05 si criteriile noi de la finalul listei.
- [-] *(anulat odata cu meniul, 2026-12-05)* **Meniul mic** (Mihai, 2026-12-04, seara): o singura coloana ingusta pe
      mijloc — marca sus cu animatia ei, categoriile dedesubt, fara
      previzualizare. Clicul pe rand alege; deschide doar butonul sau Enter;
      trecerea cu mouse-ul nu schimba alegerea.
      *Facut; ramane „da"-ul lui Mihai.*
- [-] *(anulat odata cu meniul, 2026-12-05)* **Bara laterala cu categoriile pe ecranele de lucru**, ca in Opera, cu
      marca de sus care duce inapoi in meniu. O singura data, in shell, nu in
      fiecare ecran; ascunsa pe meniu si pe „in curand".
      *Facut; ramane „da"-ul lui Mihai.*
- [-] *(anulat odata cu meniul, 2026-12-05)* **Animatiile ambientale din macheta, in meniu**: praful care deriva,
      haloul sferei care respira, steaua cazatoare. Numai cat meniul e pe
      ecran (`activ`), ca aplicatia sa nu deseneze continuu pe ecranele de
      lucru. Probate cu `captura_meniu --film`, nu doar cu o captura.
      *Facut: `cer::praf_derivant` si `cer::stea`, `activ` legat de
      generatorul shell-ului, randurile listei care se aprind pe rand.
      Ramane „da"-ul lui Mihai pe cum arata.*
- [-] *(anulat odata cu meniul, 2026-12-05)* **O singura marca**: lockup-ul din meniu si in bara ecranelor de lucru,
      in locul lui `g.motion`, cu culorile din tema (pe „luminos" numele nu mai
      e gradient alb). Captura in ambele teme.
- [-] *(anulat odata cu meniul, 2026-12-05)* **Captura langa macheta**, la aceeasi rezolutie, pereche cu pereche
      (pornire, meniu, un ecran „in curand"), si „da"-ul lui Mihai pe fiecare
      pereche. Fara asta etapa nu se bifeaza, oricat de complet ar fi codul.
      *Capturile sunt facute (`cercetare/machete/tema-spatiala/aplicatie-*.png`,
      1440x900, langa machetele HTML la aceeasi rezolutie); ramane „da"-ul.*
### Criterii noi, dupa trecerea pe zone (2026-12-05)

- [x] **Macheta zonelor, validata de Mihai inainte de orice cod.**
      `cercetare/machete/zone/` — bara laterala cu zonele, cele sase ecrane,
      intrarea, rezultatul alaturat si unificat. „E perfect. Imi place."
      (Mihai, 2026-12-05).
- [x] Bara laterala in aplicatie, in locul meniului: zonele din `Registru`,
      starea conexiunii sub `Conexiuni`, cele trei stari (lata / stransa /
      desfasurata peste continut).
- [x] Zona `Comparare offline`: text lipit, fisier `.sql` (si UTF-16, cum
      salveaza SSMS) si instantaneu `.json`, fara conexiune la baza. Si din
      `cli` (`gmotion compara-texte`). Instantaneul intra pe drumul lui
      obisnuit, nu ca al treilea fel de text.
- [x] Ecranul de rezultat isi pierde antetul propriu (marca, `Lista Esc`, tema,
      limba trec in bara) si capata `Alaturat | Unificat`.
- [x] Intrarea in trei timpi (nucleu, rotatie, carcasa) si fundalul cu panglici,
      in `rust/fereastra`, cu acelasi motor, nu cu al doilea.
- [x] Captura din aplicatie langa fiecare captura din macheta, la aceeasi
      rezolutie, si „da"-ul lui Mihai pe fiecare pereche.
      *„Da" de la Mihai, 2026-12-05: „a fost finalizata acum", inchide-o.*

- [x] poarta verde: `unelte/verifica.sh` (inclusiv wasm32 si windows-msvc)
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat

## Pasi

1. `masura_ui`: costul cerului in cele trei variante. Se alege varianta.
2. Ecranul `meniu`, static, pe materialul spatial ales la pasul 1. Fara
   animatii inca: asezarea si tastele intai.
3. Rutarea: `Registru` -> randurile meniului -> ecranul fiecarei categorii.
   Cele trei viitoare, cu ramurile lor.
4. Ecranele „in curand", unul singur parametrizat, nu trei copii.
5. Ecranul `pornire`: sfera, literele, bara de incarcare pe pasii adevarati.
   Scannerul urca pe procentul citit.
6. Mutarea lockup-ului intre pornire, meniu si antetul ecranului dedicat.
7. Steaua cazatoare, legata de o lucrare terminata pe firul de fundal, nu de
   un cronometru.
8. Capturile, langa machete, pentru „da"-ul lui Mihai.

## Jurnal de lucru

- **2026-12-05 — se renunta la meniu; navigarea trece pe o bara laterala.**
  Decizia si motivul: `JURNAL.md`, 2026-12-05. Macheta:
  `cercetare/machete/zone/zone.html`, validata de Mihai. Nimic in `rust/` inca:
  acesta e commit-ul machetei.

  Ce s-a asezat, pe scurt: bara cu zonele `Conexiuni` / `Comparare obiecte` /
  `Comparare offline`, apoi `Kit SQL pe baza` / `Analiza initiala` (in curand),
  apoi `Configurare` / `Ajutor` / tema / limba. Sfera din capul barii e si
  indicatorul de conexiune. Ecranul de rezultat are lista de obiecte, taburi,
  si cele doua vederi (alaturat / unificat).

  **Ce a iesit altfel decat planul**, adica ce am gasit doar uitandu-ma:

  1. **Glitch la pornire.** In primele ~700 ms ieseau poligoane cat ecranul.
     Doua cauze, amandoua reale: colturile celulelor se scalau fata de centrul
     sferei (acum corpurile se imprastie rigid), si perspectiva impartea la un
     numitor negativ cand `z` era mare (acum se plafoneaza la 0.4).
  2. **Alinierea celor doua coloane de cod.** La 1024 px banda de bloc din
     Before se rupea pe doua randuri si muta tot restul coloanei cu un rand
     fata de After. Benzile au acum inaltime fixa si nu curg; unde o parte are
     banda si cealalta nu, partea fara primeste o banda goala de aceeasi
     inaltime.
  3. **Bara nu se deschidea mereu la apasare.** Apasarea comuta: cu mouse-ul
     hover-ul o deschidea si clicul o inchidea inapoi; pe tactil hover-ul
     emulat facea acelasi lucru. Acum apasarea pe bara stransa o deschide,
     oriunde ar cadea, si abia a doua alege zona.
  4. **Pe telefon, alaturat nu e o comparatie.** Doua coloane puse una sub
     alta sunt doua liste. Sub 980 px ramane numai vederea unificata.
  5. **Intrarea era prea rapida** (2,8 s): nu se vedea nici sfera adunandu-se,
     nici pasii citindu-se. Ritmul sta acum intr-un singur obiect, `RITM`, si
     tine ~4,8 s.

- **2026-12-04, dupa-amiaza — meniul nou e in aplicatie.** `meniu.slint`
  refacut pe cele trei zone: lista compacta la stanga (randul ales se
  desfasoara cu descrierea si butonul `Deschide`), marca ancorata sus in banda
  din dreapta, previzualizarea dedesubt intr-o rama in raportul 1440x900.
  Latimile in `min`/`max`, probat la 1440x900 si 1024x768 (`captura_meniu`).

  **Previzualizarea e un PNG randat din acelasi editor**, nu ecranul desenat
  viu, si asta a fost singura decizie de implementare: Slint nu are scalare
  pentru o componenta oarecare, iar aplicatia nu poate porni a doua platforma
  (`MinimalSoftwareWindow` cere `set_platform`, care se cheama o data) ca sa
  randeze singura ecranul intr-un `SharedPixelBuffer`. Deci imaginea se face
  cu `unelte/previzualizare-meniu.sh`, din acelasi `captura`, si se
  commiteaza — exact varianta de rezerva scrisa in decizie.

  **Pretul, scris aici ca sa nu se uite:** imaginea se invecheste. Se
  regenereaza in acelasi commit cu orice schimbare a editorului; nimic nu
  verifica asta automat inca. O verificare in poarta ar insemna randarea
  editorului la fiecare rulare.

  **Ce a iesit altfel:** la 1024x768 lista de 248 px taia titlurile
  („Comparare…"). Minimul a urcat la 320 px, cifra probata, nu ghicita.

- **2026-12-04, dupa-amiaza — animatiile ambientale.** Mihai, dupa ce a vazut
  meniul in aplicatie: „nu mai sunt animatiile, vreau si animatiile". Intrarea
  era intacta; ce lipsea era ambientul din macheta. Decizia si pretul: in
  `JURNAL.md`.

  Praful si steaua sunt imagini facute o data in Rust; ecranul le muta.
  Haloul sferei respira (5,2 s), randurile listei se aprind pe rand
  (260 ms + 110 ms pe rand) cand se iese din intrare.

  **Ce a iesit altfel:** (1) prima stea trecea pe diagonala peste
  previzualizare si arata ca o zgarietura pe cod, nu ca o stea — a fost mutata
  in banda marcii si culcata. (2) Nu se vedea in film: la 17 s, un film de
  20 s o rata intre cadre, de-aia perioada a devenit proprietate
  (`stea-la`), iar capturile o cer la 3 s. (3) Primul test de cusatura al
  prafului **nu a cazut** cand am scos adunarea ciclica: masura densitatea pe
  coloanele de la margini, cu o toleranta care ierta orice. A fost inlocuit cu
  unul pe `Panza::aduna_ciclic`, vazut cazand.

- **2026-12-04 — meniul se regandeste: lista pe stanga, ecranul pe dreapta.**
  Mihai, dupa ce a vazut meniul aprobat: nu se vede ce se deschide. Macheta
  noua e in `cercetare/machete/meniu-previzualizare/`, decizia in `JURNAL.md`.

  Trei zone: lista compacta pe toata inaltimea la stanga; marca ancorata sus in
  banda din dreapta; dedesubt previzualizarea, care e **chiar ecranul de
  comparare**, randat intreg si micsorat, cu praful stelar peste el. S-a ales
  zona cu zona, din cate cinci variante puse alaturi (lista: „compacta";
  marca: lockup centrat, dar ancorat sus; previzualizare: ecranul insusi).

  **Previzualizarea nu e o schita.** O a doua macheta a aceluiasi ecran
  divergeaza de el si nimeni nu observa. Pentru Slint inseamna ca ecranul de
  comparare trebuie sa se poata desena la scara, intr-un dreptunghi dat.

  **Redimensionarea intra in macheta, nu dupa.** Fereastra nu are latime fixa:
  lista `flex: 0 1 360px` intre 248 si 430, fara `flex-wrap`, banda marcii in
  `clamp`, iar previzualizarea se rescaleaza la fiecare redimensionare.
  Probat la 1440x900 si 1024x768.

  **Marca devine una singura**, folosita si in bara ecranelor de lucru in locul
  lui `g.motion`, si isi ia culorile din tema (pe luminos gradientul alb al
  numelui era invizibil — l-am vazut disparand in verificare).

  **Ce a iesit altfel:** am pornit refacand ecranul de comparare dupa o
  macheta veche, fiindca sesiunea era pe `claude/clever-cerf-hjk2qh`, cu trei
  commit-uri in urma fata de `claude/admiring-mccarthy-o6s86e`. Mihai a trimis
  o captura a aplicatiei de azi si asa s-a vazut. Pasul 0 din `CLAUDE.md`
  exista exact pentru asta si nu l-am facut. Branch-ul a fost adus la zi
  (`merge --ff-only`) inainte de commit.

  Ecranul din macheta e refacut dupa `rust/fereastra/ui/editor.slint`, cu
  cotele reale (rand 22 px, jgheab 44 px, bara de sus 56, cea de jos 26) si cu
  **ambele palete din `jetoane.rs`** ca jetoane, nu culori scrise de mana.

- **2026-11-28, seara — intrarea.** „Du-o pana la capat". Intrarea e gata:
  marca mare in mijloc, bara cu pasii adevarati de pornire si durata
  fiecaruia, apoi aceeasi marca pleaca spre locul ei din meniu si randurile
  se aprind. Orice tasta sau clic sare peste.

  **Abatere de la plan, cu motiv.** Criteriul cerea un ecran nou, `pornire`.
  L-am facut stare a ecranului de meniu (`intrare`), fiindca doua ecrane din
  shell nu pot decat sa se stinga unul in altul: marca ar fi disparut din
  mijloc si ar fi aparut, alta, in dreapta. Asa e acelasi obiect, si se muta
  (`animate x, y, marime`, 620 ms) — exact ce arata macheta.

  **Pasii sunt adevarati.** Se masoara la pornire (jurnal, sesiuni, module,
  configurare, interfata) si se arata cu durata lor, cate unul la 190 ms.
  Daca pornirea tine 12 ms, atat scrie: nu exista bara umflata ca sa para
  ca se intampla ceva.

  **Ce a iesit altfel:** capturile prindeau animatia la inceput. Intr-un
  harness fara bucla de evenimente, ceasul animatiilor nu bate singur —
  `slint::platform::update_timers_and_animations()` trebuie chemat de mana
  intre cadre. Pana atunci, `captura_meniu` arata marca inca in mijloc pe
  ecranul de meniu.

- **2026-11-28, mai tarziu — meniul merge.** Mihai: „termina ce e de
  terminat si fa-mi main-ul". Etapa 33 s-a inchis (vezi acolo de ce), etapa
  asta a pornit.

  **Masuratoarea, intai** (`cargo run --release -p gmotion-fereastra
  --example masura_cer`, meniul la 1920x1080, randare software):

  | varianta | mediu | p95 | maxim |
  |---|---|---|---|
  | fara cer | 2,0 ms | 2,3 | 2,4 |
  | cer ca imagine | 4,7 ms | 5,3 | 5,6 |
  | cer refacut la fiecare cadru | 8,8 ms | 11,9 | 14,1 |

  Deci cerul ca imagine costa **+2,7 ms pe cadru**, si se plateste doar cand
  se schimba ceva pe ecran (meniul nu se deruleaza si nu se reda in repaus).
  Facerea imaginii tine ~50 ms, o data per marime de fereastra. Un cer care
  se misca ar costa de trei ori mai mult; nu intra.

  **Sfera:** nici cadre pregenerate, nici rasterizare pe cadru, ci a treia
  cale — desenata in pixeli in Rust **o singura data**, intr-un
  `SharedPixelBuffer` (`fereastra::cer`). Fara dependinta noua, fara nimic
  in binar, si se poate lega mai tarziu de date (fisura e deja parametru).

  **Ce s-a facut:** ecranele `meniu` si `curand` (numerele 4 si 5 in shell),
  categoriile din `Registru` prin `app::meniu`, textele in romana si
  engleza, tastele cu teste headless, paleta `Spatiu` care nu asculta de
  comutatorul de tema, si `captura_meniu` pentru capturile de langa macheta.
  Poarta verde, inclusiv wasm32 si windows-msvc (tintele au fost instalate
  in container).

  **Ce a iesit altfel:** testul `generatorul_gaseste_declaratiile_fiecarui_ecran`
  cerea peste 10 declaratii pe ecran. Meniul are 9, „in curand" 7. Pragul era
  arbitrar si masura altceva decat intentia lui; l-am coborat la 5, cu motivul
  scris langa el.

- **2026-11-28** Criteriile scrise, etapa inca nepornita (33 e activa).
  Machetele si prototipul rulabil sunt gata si
  aprobate; nu s-a atins inca niciun fisier din `rust/`. Presupunerea cu care
  s-au scris criteriile: „tema spatiala" inseamna taietura din `JURNAL.md`
  (spatial pe pornire si meniu, sculptat pe ecranele de lucru). Daca Mihai
  vrea spatial si pe ecranele de lucru, criteriile de mai sus se rescriu
  inainte de a incepe, si se masoara intai derularea listei peste cer.

- **2026-12-05, seara — portarea machetei zonelor in aplicatie (pasii 1-5).**
  Cinci commit-uri: bara laterala in shell, sfera barii ca indicator de
  conexiune cu marca intreaga in cap, intrarea in trei timpi pe fundal de
  panglici, scoaterea antetului propriu al ecranelor de lucru, si compararea
  offline prin modul si din `cli`. Poarta verde la fiecare.

  **Ce a iesit altfel decat planul:**

  1. **Un `if` nu se vede intr-o componenta care mosteneste un layout.**
     `Marca inherits HorizontalLayout` desena doar sfera; paranteze, glifa si
     cuvant lipseau fara nicio eroare. S-a facut `Rectangle` cu layout
     inauntru. Masurat cu PIL pe captura, nu ghicit.
  2. **Panglicile aproape invizibile** la prima randare: macheta le deseneaza
     pe fond curat, aici cad peste cerul cu stele. Alpha x1.6, fara impartirea
     la doi.
  3. **Ecranele de lucru nu mai au antet deloc.** Nu era in plan ca o
     consecinta: scotand marca si bazele din antet, tema si limba au ramas
     fara loc, si au trecut in bara, pe shell. Trei teste de clic care cautau
     butoane la coordonate scrise de mana au cazut si cauta acum.
  4. **Compararea offline era in spatele unui buton.** Isi facea singura
     obiectele in `app`, deci `cli` n-avea cum s-o ruleze (CLAUDE.md §3).
     Drumul comun a urcat in `modul::compara_texte`; `gmotion compara-texte`
     intra pe acelasi.
  5. **Citirea unui `.sql` a urcat in platforma.** Fereastra si `cli` citesc
     acelasi fisier, deci trebuie sa-l citeasca la fel; `read_to_string`
     cadea pe UTF-16, cum salveaza SSMS pe „Unicode". `GM-PLAT-016/017`.
  6. **Zona offline nu e un ecran.** Panoul sta peste conectare, deci
     `deschide_id` o refuza ca pe ajutor. Macheta o deseneaza ca ecran
     propriu — diferenta de cerut lui Mihai inainte de bifa.

## Ce a iesit altfel decat planul

- **Meniul de pe tot ecranul a disparut.** Etapa s-a deschis pentru un meniu
  spatial cu patru directii; pe drum s-a micsorat, apoi Mihai a cerut zone
  intr-o bara laterala permanenta (`JURNAL.md`, 2026-12-05). Criteriile
  meniului au ramas in lista, marcate anulate, nu bifate.
- Intrarea a iesit o stare, nu un ecran, apoi a devenit intrarea in trei
  timpi pe panglici.
- Compararea offline (text, `.sql`, instantaneu) a intrat in etapa, desi nu
  era in planul initial: a venit cu macheta zonelor.
- Etapa s-a inchis pe „da"-ul global al lui Mihai (2026-12-05), nu pereche cu
  pereche; cele trei diferente fata de macheta sunt in
  `cercetare/machete/zone/aplicatie/README.md`.
