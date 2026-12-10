"""Foaia etapei 44: pe randuri ecranele, pe coloane marimile de fereastra.

Fiecare captura e micsorata la aceeasi inaltime de celula, pastrandu-si
proportiile, ca sa se vada cum se aseaza ecranul, nu doar daca incape.
Se strica astfel: o captura lipsa (celula goala, cu numele ei scris).

    python3 -I unelte/foaie-marimi.py <director> 900x560 1024x768 ...
"""
import os
import sys

from PIL import Image, ImageDraw

ECRANE = [
    ("intrare", "intro-05.60.png"),
    ("conexiuni", "conexiuni.png"),
    ("bara deschisa", "bara-deschisa.png"),
    ("in curand", "curand.png"),
    ("offline", "offline.png"),
    ("sesiuni", "sesiuni.png"),
    ("kit", "kit.png"),
    ("lista", "lista.png"),
    ("lista cu detalii", "detalii.png"),
    ("editor", "editor.png"),
    ("deploy", "deploy.png"),
]
H = 300


def main():
    out, marimi = sys.argv[1], sys.argv[2:]
    lat = [int(H * int(m.split("x")[0]) / int(m.split("x")[1])) for m in marimi]
    eticheta = 150
    foaie = Image.new("RGB", (eticheta + sum(lat) + 10 * len(lat), 30 + (H + 10) * len(ECRANE)), (24, 26, 34))
    d = ImageDraw.Draw(foaie)
    x = eticheta
    for m, w in zip(marimi, lat):
        d.text((x + 4, 8), m, fill=(220, 220, 220))
        x += w + 10
    for r, (nume, fisier) in enumerate(ECRANE):
        y = 30 + r * (H + 10)
        d.text((8, y + H // 2), nume, fill=(220, 220, 220))
        x = eticheta
        for m, w in zip(marimi, lat):
            cale = os.path.join(out, m, fisier)
            if os.path.exists(cale):
                foaie.paste(Image.open(cale).convert("RGB").resize((w, H)), (x, y))
            else:
                d.rectangle((x, y, x + w, y + H), outline=(200, 60, 60))
                d.text((x + 6, y + 6), "lipseste " + fisier, fill=(200, 60, 60))
            x += w + 10
    cale = os.path.join(out, "foaie.png")
    foaie.save(cale)
    print(cale)


if __name__ == "__main__":
    main()
