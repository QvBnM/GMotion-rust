# Etapa 47 — Jurnal de diagnostic: sughituri, conflicte, discrepante

**Stare:** INCHEIATA
**Branch:** claude/clever-cerf-hjk2qh
**Deschisa:** 2026-12-11 · **Incheiata:** 2026-12-11

## Scop

Mihai: „a sughitat undeva si dupa a revenit", iar jurnalul nu spunea nimic.
La final, jurnalul sesiunii spune singur, fara `--fps` si fara alt nivel,
cand interfata s-a oprit, cat, dupa ce actiune, pe ce ecran si ce bucata a
redesenarii a tinut-o, cand si-a revenit, plus un rezumat periodic cu cadre,
conflicte de imprumut, discrepante de ecran si lucrari lente din fundal.

## Criterii de terminare

- [x] un sughit (bucla ferestrei oprita >= 50 ms) intra in jurnal o data
      per episod, cand s-a terminat: inceput, durata, cate opriri, cea mai
      lunga, ecranul, ultima actiune, cauza cunoscuta (redesenare pe bucati
      sau comanda lenta); calculul e pur, cu teste
- [x] o bucla oprita peste un minut (somn, hibernare) nu e raportata ca
      sughit
- [x] ceasul de garda spune si cat a tinut blocajul cand interfata revine
- [x] fiecare conflict de imprumut (redesenare sarita, hover sarit, wrap
      sarit) si fiecare discrepanta de ecran se numara si apar in rezumat
- [x] cadrele se masoara mereu (nu doar cu `--fps`); rezumatul o data pe
      minut, doar daca s-a intamplat ceva, cu cadre, p99, max, peste 16,7 ms,
      sughituri, timp blocat, conflicte, discrepante, redesenari si comenzi
      lente, lucrari din fundal lente
- [x] „redesenare lenta" are ecranul si bucatile; o lucrare din fundal peste
      prag e `info` cu durata
- [x] proba: binarul rulat pe Linux scrie in jurnal un sughit provocat si
      rezumatul
- [x] poarta verde: `unelte/verifica.sh`
- [x] `STARE.md` actualizat
- [x] `JURNAL.md` completat, daca s-a luat vreo decizie

## Pasi

1. `app/src/diagnostic.rs`: detectorul de sughituri, contoarele, rezumatul.
2. Legaturile din `main.rs`: bataia ceasului, garda, redesenarea, comenzile,
   imprumuturile, discrepanta, cadrele mereu masurate.
3. `fir.rs`: lucrarile lente din fundal la `info`.
4. Proba, poarta, documente.

## Jurnal de lucru

- **2026-12-11** Deschisa. `diagnostic.rs` cu 8 teste; legaturile in
  `main.rs`, `fir.rs`, `cadre.rs`. Proba pe release sub Xvfb, cu
  SIGSTOP/SIGCONT pe proces: opririle de 0,6 s si 0,3 s, la 0,4 s una de
  alta, au iesit un singur sughit (`opriri=2 blocat_ms=843`); oprirea de
  2,5 s a dat garda (`interfata nu raspunde`, apoi `raspunde din nou
  ms_blocat=3002`) si sughitul ei; rezumatul a venit la un minut. Prima
  proba a trimis semnalele la `xvfb-run`, nu la aplicatie (`pgrep -f`
  prindea si wrapper-ul): ce a aratat erau opririle reale ale build-ului
  debug, toate cu `cauza=necunoscuta`. De aici a treia cauza posibila,
  cadrul Slint lung (`noteaza_cadru`), care nu calca o cauza mai precisa.

## Ce a iesit altfel decat planul

Sursa opririlor a iesit bataia ceasului, nu durata cadrelor: prinde si ce
se intampla intre cadre. A trebuit si o a treia cauza (cadrul Slint lung),
altfel opririle din desenarea Slint ramaneau toate `necunoscuta`. Primul
jurnal real de la Mihai (2026-12-11) a aratat un singur sughit de 50 ms la
deschiderea unui tab, cu cauza scrisa: exact ce trebuia sa se vada.
