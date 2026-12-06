# Etapa 36: scriptul de deploy in fereastra

Directia (Mihai, 2026-12-06): nu un ecran nou, ci **compararea obisnuita,
tintita**. Scriptul da amprenta (obiectele pe care le atinge); din baza se
citesc doar acelea; Before = baza, After = scriptul; lista si editorul sunt
cele de la „Comparare obiecte", cu bara laterala si marca.

| Fisier | Ce e |
|---|---|
| `comparare-tintita-1440x900.png` | captura din aplicatia reala (`captura_lista`) pe `tintit.json`: Before = CharismaProd, After = obiectele din `deploy_4.12.sql` |
| `0-cli-azi.png` | ce exista azi: `gmotion analizeaza-script` |

```
cargo run --release -p gmotion-app --example captura_lista -- \
    ../cercetare/machete/etapa-36/tintit.json CharismaProd deploy_4.12.sql \
    comparare-tintita-1440x900.png dbo.pFactura --toate --latime 1440 --inaltime 900
```

`tintit.json` e facut de mana din analiza scriptului; in aplicatie il va
face `analizeaza_script` (`script` / `baza_obiecte`). Primul desen, cu ecrane
proprii desenate de mana, e in istoricul git (commit 88fe688).
