# Etapa 40: Upgrade CORE in fereastra

Directia, ca la Kit SQL (etapa 36): nu un ecran nou, ci **compararea
obisnuita, tintita**. Before = MARTOR, After = UPGRADE, de pe acelasi server;
analiza modulului `upgrade` alege ce obiecte intra in lista (doar cele care
cer lucru); lista si editorul sunt cele de la „Comparare obiecte". Sesiunea e
aceeasi ca a compararii obisnuite MARTOR / UPGRADE, ca textele finale facute
aici sa ajunga in pachet (si in `gmotion upgrade pachet`).

| Pas | Fisier | Ce arata |
|---|---|---|
| 1-2. zona Upgrade CORE, Before = MARTOR, After = UPGRADE | `p1.png` | conectarea, cu butonul „Analizeaza upgrade-ul" |
| 3-4. lista restransa, cu banda | `p2.png` | clasele, verificarile cazute pe UPGRADE, coloana text final |
| 5. pachetul pentru productie | `p3.png` | productia, licenta (din UPGRADE), scripturile clientului, conflictele nerefacute |

Toate trei sunt **macheta** (`upgrade.html`), cu bara reala din captura
etapei 36. Se refac cu:

```
node cercetare/machete/etapa-40/randeaza.js $PWD/cercetare/machete/etapa-40/upgrade.html cercetare/machete/etapa-40
```

(Playwright, viewport 1440x900, cate o captura pe `section#p1..p3`.)

**De decis de Mihai inainte de cod:** daca lista arata si clasa ca coloana
(macheta) sau doar culoarea punctului; daca pachetul se scrie din dialog
(macheta) sau ajunge comanda `gmotion upgrade pachet` precompletata.
