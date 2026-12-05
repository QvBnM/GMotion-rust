# Capturile din aplicatie, perechi cu macheta

Toate la 1440x900, tema intunecata, limba romana. Macheta e tinta; o
diferenta se cere inainte, nu se explica dupa (CLAUDE.md §10).

| Din aplicatie | Perechea din macheta | Cine o face |
|---|---|---|
| `intrare-faza0-1440x900.png` | `../capturi/intrare-aduna.png` | `captura_intrare` |
| `intrare-faza1-1440x900.png` | `../capturi/intrare-aprindere.png` | `captura_intrare` |
| `intrare-faza2-1440x900.png` | `../capturi/intrare-pasi.png` | `captura_intrare` |
| `bara-lata-1440x900.png` | `../capturi/conexiuni-lat.png` | `captura_intrare` |
| `bara-stransa-1440x900.png` | `../capturi/conexiuni-lat.png` (bara stransa) | `captura_intrare` |
| `bara-deschisa-1440x900.png` | bara stransa, deschisa peste continut | `captura_intrare` |
| `lista-1440x900.png` | `../capturi/rezultat.png` | `captura_lista` |
| `offline-1440x900.png` | `../capturi/offline.png` | `captura_conectare --offline` |
| `offline-obiecte-1440x900.png` | (nu e in macheta) lista de obiecte a unui instantaneu | `captura_conectare --offline --obiecte` |
| `curand-1440x900.png` | `../capturi/curand-kit.png` | `captura_intrare` |
| `bara-lata-actualizare-1440x900.png`, `bara-stransa-actualizare-1440x900.png` (si `-luminos`) | `bara-lata` / `bara-stransa` de mai sus: aceeasi bara, cu butonul „Versiune noua" deasupra temei (etapa 35, abatere aprobata de Mihai) | `captura_intrare` (`--tema luminos`) |

```
cargo run --release -p gmotion-app --example captura_intrare -- <director>
cargo run --release -p gmotion-app --example captura_lista -- \
    referinta/instantanee/testsimilitudine.json CharismaERP_GetsBet \
    CharismaERP_GetsBet_Copy lista.png --latime 1440 --inaltime 900
cargo run --release -p gmotion-fereastra --example captura_conectare -- \
    offline.png --offline --latime 1440 --inaltime 900
```

**Diferente fata de macheta, de hotarat cu Mihai:**

1. **Compararea offline e un panou peste conectare, nu un ecran al ei.**
   Macheta o deseneaza ca zona proprie, cu capul „Comparare offline" si cele
   doua casete in pagina. In aplicatie, panoul exista deja din etapele
   dinainte si s-a legat la zona din bara. Tot de acolo vine si a doua
   diferenta: macheta pune trei file pe fiecare caseta
   (`Text` / `Fisier .sql` / `Instantaneu`), aplicatia are butonul
   „Fisier .sql" pe fiecare parte si un singur „Instantaneu .json" jos.
   Din instantaneu se alege **un** obiect, dintr-o lista `BAZA · schema.nume`
   (macheta nu arata lista). Tragerea fisierului cu mouse-ul exista, dar nu
   se poate proba fara ecran: de incercat pe Windows.
2. **Tema si limba sunt in josul barii**, unde macheta nu are nimic: le
   purta antetul fiecarui ecran, iar antetele s-au scos. In bara stransa
   ramane doar tema — numele limbii nu incape in 64 px.
3. **`Configurare` poarta pastila „in curand"**; in macheta nu o are, dar
   ecranul chiar nu exista inca.
