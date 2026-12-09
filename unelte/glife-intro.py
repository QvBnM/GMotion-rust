#!/usr/bin/env python3
# Glifele intro-ului D, randate o data din Geist Mono 500 la 160 px:
# cifrele bitilor (0, 1) si literele marcii (g, m, M, o, t, i, n).
# fereastra nu are rasterizator de fonturi; intro-ul isi deseneaza marca in
# pixeli (`fereastra::glife`), deci ia formele de aici.
#
# Se regenereaza doar daca se schimba fontul sau setul de litere:
#   python3 -I unelte/glife-intro.py
# Formatul: "GLF1", numarul de glife (u8), apoi pe fiecare: caracterul (u8),
# latime, inaltime (u16), stanga, sus fata de linia de baza (i16), avansul
# (u16), apoi latime * inaltime octeti de acoperire. Totul little-endian.
import os
import struct
import sys

from PIL import Image, ImageDraw, ImageFont

RAD = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FONT = os.path.join(RAD, "rust", "fereastra", "fonturi", "GeistMono-500.ttf")
IESIRE = os.path.join(RAD, "rust", "fereastra", "fonturi", "glife-intro.bin")
EM = 160
LITERE = "01gmMotin"


def main():
    f = ImageFont.truetype(FONT, EM)
    out = bytearray(b"GLF1")
    out.append(len(LITERE))
    for c in LITERE:
        l, t, r, b = f.getbbox(c, anchor="ls")
        w, h = r - l, b - t
        img = Image.new("L", (w, h), 0)
        ImageDraw.Draw(img).text((-l, -t), c, font=f, fill=255, anchor="ls")
        avans = round(f.getlength(c))
        out += struct.pack("<BHHhhH", ord(c), w, h, l, t, avans)
        out += img.tobytes()
    with open(IESIRE, "wb") as g:
        g.write(out)
    print(f"{IESIRE}: {len(out)} octeti", file=sys.stderr)


if __name__ == "__main__":
    main()
