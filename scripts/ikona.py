#!/usr/bin/env python3
"""Vygeneruje ikonu programu pro Windows: crates/logicflow/assets/logicflow.ico.

Kreslí stejný vektor jako draw_icon() v crates/logicflow/src/splash.rs (zelený
obdélníkový průběh na tmavém zaobleném čtverci), v několika velikostech
(16 až 256 px, PNG uvnitř ICO). Soubor .ico se vkládá do logicflow.exe při
sestavení pro Windows (crates/logicflow/build.rs). Při změně ikony v programu
spusťte skript znovu a výsledek zapište do gitu.

Potřebuje Pillow (pip install pillow).

  python3 scripts/ikona.py          zapíše crates/logicflow/assets/logicflow.ico
  python3 scripts/ikona.py CESTA    zapíše do jiného souboru

[en] Generates the program icon for Windows: crates/logicflow/assets/logicflow.ico.

It draws the same vector as draw_icon() in crates/logicflow/src/splash.rs (a green
square wave on a dark rounded square), in several sizes (16 to 256 px, PNG inside
the ICO). The .ico file is embedded into logicflow.exe when building for Windows
(crates/logicflow/build.rs). When the icon in the program changes, run the script
again and commit the result.

It needs Pillow (pip install pillow).

  python3 scripts/ikona.py          writes crates/logicflow/assets/logicflow.ico
  python3 scripts/ikona.py PATH     writes to another file
"""

import io
import struct
import sys
from pathlib import Path

from PIL import Image, ImageDraw

# Barvy a průběh: stejné jako v splash.rs (plátno 64 × 64).
# [en] Colours and waveform: the same as in splash.rs (64 × 64 canvas).
BG, BORDER, GREEN = (0x30, 0x30, 0x30), (0x58, 0x58, 0x58), (0x7E, 0xE0, 0x7E)
WAVE = [(6, 40), (16, 40), (16, 22), (32, 22), (32, 40), (48, 40), (48, 22), (58, 22)]

# Velikosti ikony v souboru ICO (Průzkumník vybere nejbližší).
# [en] Icon sizes in the ICO file (Explorer picks the closest one).
SIZES = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]

VYCHOZI = Path(__file__).resolve().parent.parent / "crates/logicflow/assets/logicflow.ico"


def kresli(velikost, ss=8):
    """Ikona v dané velikosti (kreslí se zvětšená a zmenší, aby byly hrany hladké).

    [en] The icon at the given size (drawn enlarged and scaled down for smooth edges).
    """
    n = velikost * ss
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    s = n / 64.0
    d.rounded_rectangle([0, 0, n - 1, n - 1], radius=10 * s, fill=BG + (255,),
                        outline=BORDER + (255,), width=max(1, round(s)))
    body = [(x * s, y * s) for x, y in WAVE]
    w = max(1, round(5 * s))
    d.line(body, fill=GREEN + (255,), width=w, joint="curve")
    for x, y in (body[0], body[-1]):
        d.ellipse([x - w / 2, y - w / 2, x + w / 2, y + w / 2], fill=GREEN + (255,))
    return img.resize((velikost, velikost), Image.LANCZOS)


def ico(velikosti):
    """Soubor ICO s PNG obrázky ve všech velikostech.

    [en] An ICO file with PNG images in all sizes.
    """
    bloky = []
    for v in velikosti:
        b = io.BytesIO()
        kresli(v).save(b, "PNG")
        bloky.append((v, b.getvalue()))
    out = bytearray(struct.pack("<HHH", 0, 1, len(bloky)))
    posun = 6 + 16 * len(bloky)
    for v, data in bloky:
        out += struct.pack("<BBBBHHII", v % 256, v % 256, 0, 0, 1, 32, len(data), posun)
        posun += len(data)
    for _, data in bloky:
        out += data
    return bytes(out)


if __name__ == "__main__":
    cil = Path(sys.argv[1]) if len(sys.argv) > 1 else VYCHOZI
    cil.parent.mkdir(parents=True, exist_ok=True)
    cil.write_bytes(ico(SIZES))
    print(f"{cil}: {cil.stat().st_size} B, velikosti {SIZES}")
