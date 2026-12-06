# Etapa 36: scriptul de deploy in fereastra

Directia (Mihai, 2026-12-06): nu un ecran nou, ci **compararea obisnuita,
tintita**. Scriptul da amprenta (obiectele pe care le atinge); din baza se
citesc doar acelea; Before = baza, After = scriptul; lista si editorul sunt
cele de la „Comparare obiecte", cu bara laterala si marca.

Drumul intreg, in ordine:

| Pas | Fisier | De unde |
|---|---|---|
| 1. conectezi serverul (Before) la Conexiuni | `pas1-conexiuni.png` | captura reala (`../zone/aplicatie/bara-lata-1440x900.png`) |
| 2-4. Kit SQL pe baza: alegi baza, tragi scriptul | `pas2-kit-gol.png` | **macheta** (`kit-sql.html`), cu bara reala din captura |
| 5-6. scriptul citit: amprenta, Compara | `pas5-script-incarcat.png` | **macheta** (`kit-sql.html`) |
| 7. Comparare obiecte, doar obiectele din script | `pas7-comparare.png` | captura reala (`captura_lista`) pe `tintit.json` |
| 8. dublu clic: editorul Before / After | `pas8-editor.png` | captura reala (`captura_flux`) pe `tintit.json` |
| azi, in linia de comanda | `0-cli-azi.png` | `gmotion analizeaza-script` |

```
cargo run --release -p gmotion-app --example captura_lista -- \
    ../cercetare/machete/etapa-36/tintit.json CharismaProd deploy_4.12.sql \
    pas7-comparare.png dbo.pFactura --toate --latime 1440 --inaltime 900
cargo run --release -p gmotion-app --example captura_flux -- \
    ../cercetare/machete/etapa-36/tintit.json CharismaProd deploy_4.12.sql \
    lista.png pas8-editor.png dbo.pFactura
```

`tintit.json` e facut de mana din analiza scriptului; in aplicatie il va
face `analizeaza_script` (`script` / `baza_obiecte`). Primul desen, cu ecrane
proprii desenate de mana, e in istoricul git (commit 88fe688).
