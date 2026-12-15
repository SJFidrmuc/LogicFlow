#!/usr/bin/env python3
"""Balíček MSIX pro Microsoft Store: číslo verze a složka k zabalení.

Z hotového logicflow.exe (ze ZIPu vydání) vytvoří složku s AppxManifest.xml, ikonami
a soubory; do balíčku .msix ji zabalí `makeappx pack` z Windows SDK (workflow
`ms-store.yml`). Příkazy:

  store-verze X.Y.Z                 vypíše číslo verze pro Store (0.4.0 -> 1.4.0.0)
  rozlozeni --slozka S --exe E ...  vytvoří složku k zabalení (viz --help)
  test                              kontrola na ukázkových datech (spouští CI)

Číslo verze: Store nepřipouští verzi začínající nulou a čtvrté číslo musí být 0.
Proto se k hlavnímu číslu programu přičte 1: 0.4.0 -> 1.4.0.0, 0.5.0 -> 1.5.0.0,
1.0.0 -> 2.0.0.0. V programu a v nápovědě zůstává původní číslo.
Identita (název, vydavatel) se bere z Partner Center -> Správa produktu -> Identita produktu.

[en] MSIX package for the Microsoft Store: version number and the folder to pack.

From a finished logicflow.exe (from the release ZIP) it creates a folder with
AppxManifest.xml, icons and files; `makeappx pack` from the Windows SDK packs it into
an .msix (workflow `ms-store.yml`). Commands:

  store-verze X.Y.Z                 prints the Store version number (0.4.0 -> 1.4.0.0)
  rozlozeni --slozka S --exe E ...  creates the folder to pack (see --help)
  test                              check on sample data (run by CI)

Version number: the Store does not allow a version starting with zero and the fourth
number must be 0. So 1 is added to the program's major number: 0.4.0 -> 1.4.0.0,
0.5.0 -> 1.5.0.0, 1.0.0 -> 2.0.0.0. The program and the help keep the original number.
The identity (name, publisher) comes from Partner Center -> Product management ->
Product identity.
"""

import argparse
import io
import re
import shutil
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path
from xml.sax.saxutils import escape

# Barvy ikony: stejný vektor jako draw_icon() v crates/logicflow/src/splash.rs (plátno 64x64).
# [en] Icon colours: the same vector as draw_icon() in crates/logicflow/src/splash.rs (64x64 canvas).
BG, BORDER, GREEN = (0x30, 0x30, 0x30), (0x58, 0x58, 0x58), (0x7E, 0xE0, 0x7E)
WAVE = [(6, 40), (16, 40), (16, 22), (32, 22), (32, 40), (48, 40), (48, 22), (58, 22)]

# Popis aplikace v manifestu.
# [en] Application description in the manifest.
POPIS = (
    "Simulátor logických obvodů pro výuku číslicové techniky: hradla, klopné obvody, "
    "čítače, funkční bloky, podobvody, časový diagram a pravdivostní tabulka."
)


def store_verze(verze):
    """Číslo verze programu (X.Y.Z) na číslo balíčku pro Store (X+1.Y.Z.0).

    [en] Program version (X.Y.Z) to the Store package version (X+1.Y.Z.0).
    """
    m = re.fullmatch(r"v?(\d+)\.(\d+)\.(\d+)", verze)
    if not m:
        sys.exit(f"Neplatná verze „{verze}“, čekám X.Y.Z / [en] invalid version, expected X.Y.Z")
    x, y, z = (int(c) for c in m.groups())
    if max(x + 1, y, z) > 65535:
        sys.exit("Číslo verze je pro Store příliš velké / [en] the version number is too large for the Store")
    return f"{x + 1}.{y}.{z}.0"


def kresli_ikonu(velikost, podklad=True, ss=4):
    """Ikona programu jako obrázek (supersampling), plátno průhledné.

    [en] The program icon as an image (supersampling), transparent canvas.
    """
    from PIL import Image, ImageDraw

    n = velikost * ss
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    s = n / 64.0
    if podklad:
        d.rounded_rectangle([0, 0, n - 1, n - 1], radius=10 * s, fill=BG + (255,),
                            outline=BORDER + (255,), width=max(1, round(s)))
    body = [(x * s, y * s) for x, y in WAVE]
    w = max(1, round(5 * s))
    d.line(body, fill=GREEN + (255,), width=w, joint="curve")
    for x, y in (body[0], body[-1]):
        d.ellipse([x - w / 2, y - w / 2, x + w / 2, y + w / 2], fill=GREEN + (255,))
    return img.resize((velikost, velikost), Image.LANCZOS)


def kresli_siroke(sirka, vyska):
    """Široká dlaždice: ikona na tmavém pozadí.

    [en] Wide tile: the icon on a dark background.
    """
    from PIL import Image

    zaklad = Image.new("RGBA", (sirka, vyska), BG + (255,))
    ikona = kresli_ikonu(int(vyska * 0.7))
    zaklad.alpha_composite(ikona, ((sirka - ikona.width) // 2, (vyska - ikona.height) // 2))
    return zaklad


def ikony(slozka):
    """Zapíše ikony (více měřítek a velikostí) do `slozka`/Assets.

    [en] Writes the icons (several scales and sizes) into `slozka`/Assets.
    """
    cil = Path(slozka) / "Assets"
    cil.mkdir(parents=True, exist_ok=True)

    def uloz(nazev, obrazek):
        obrazek.save(cil / nazev, "PNG")

    for sc, px in ((100, 44), (125, 55), (150, 66), (200, 88), (400, 176)):
        uloz(f"Square44x44Logo.scale-{sc}.png", kresli_ikonu(px))
    for t in (16, 24, 32, 48, 256):
        uloz(f"Square44x44Logo.targetsize-{t}.png", kresli_ikonu(t))
        uloz(f"Square44x44Logo.targetsize-{t}_altform-unplated.png", kresli_ikonu(t, podklad=False))
    for sc, px in ((100, 150), (125, 188), (150, 225), (200, 300), (400, 600)):
        uloz(f"Square150x150Logo.scale-{sc}.png", kresli_ikonu(px))
    for sc, (w, h) in ((100, (310, 150)), (125, (388, 188)), (150, (465, 225)),
                       (200, (620, 300)), (400, (1240, 600))):
        uloz(f"Wide310x150Logo.scale-{sc}.png", kresli_siroke(w, h))
    for sc, px in ((100, 50), (125, 63), (150, 75), (200, 100), (400, 200)):
        uloz(f"StoreLogo.scale-{sc}.png", kresli_ikonu(px))


def manifest(nazev, vydavatel, vydavatel_zobrazeny, verze, arch):
    """Text souboru AppxManifest.xml.

    [en] Text of the AppxManifest.xml file.
    """
    uvozovky = {'"': "&quot;"}
    return f'''<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
         xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
         xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
         IgnorableNamespaces="uap rescap">
  <Identity Name="{escape(nazev, uvozovky)}" Publisher="{escape(vydavatel, uvozovky)}" Version="{verze}" ProcessorArchitecture="{arch}" />
  <Properties>
    <DisplayName>LogicFlow</DisplayName>
    <PublisherDisplayName>{escape(vydavatel_zobrazeny)}</PublisherDisplayName>
    <Logo>Assets\\StoreLogo.png</Logo>
  </Properties>
  <Dependencies>
    <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0" />
    <PackageDependency Name="Microsoft.VCLibs.140.00.UWPDesktop" MinVersion="14.0.24217.0" Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" />
  </Dependencies>
  <Resources>
    <Resource Language="cs-CZ" />
    <Resource Language="en-US" />
  </Resources>
  <Applications>
    <Application Id="LogicFlow" Executable="logicflow.exe" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements DisplayName="LogicFlow" Description="{escape(POPIS, uvozovky)}"
                          BackgroundColor="transparent"
                          Square150x150Logo="Assets\\Square150x150Logo.png"
                          Square44x44Logo="Assets\\Square44x44Logo.png">
        <uap:DefaultTile Wide310x150Logo="Assets\\Wide310x150Logo.png" />
      </uap:VisualElements>
      <Extensions>
        <uap:Extension Category="windows.fileTypeAssociation">
          <uap:FileTypeAssociation Name="logicflow">
            <uap:DisplayName>Obvod LogicFlow</uap:DisplayName>
            <uap:SupportedFileTypes>
              <uap:FileType>.logicflow</uap:FileType>
            </uap:SupportedFileTypes>
          </uap:FileTypeAssociation>
        </uap:Extension>
        <uap:Extension Category="windows.fileTypeAssociation">
          <uap:FileTypeAssociation Name="lflib">
            <uap:DisplayName>Knihovna prvků LogicFlow</uap:DisplayName>
            <uap:SupportedFileTypes>
              <uap:FileType>.lflib</uap:FileType>
            </uap:SupportedFileTypes>
          </uap:FileTypeAssociation>
        </uap:Extension>
      </Extensions>
    </Application>
  </Applications>
  <Capabilities>
    <rescap:Capability Name="runFullTrust" />
  </Capabilities>
</Package>
'''


def rozlozeni(slozka, exe, arch, verze, licence, readme, nazev, vydavatel, vydavatel_zobrazeny,
              s_ikonami=True):
    """Vytvoří složku k zabalení: program, licence, README, manifest a ikony.

    [en] Creates the folder to pack: program, licence, README, manifest and icons.
    """
    cil = Path(slozka)
    if cil.exists():
        shutil.rmtree(cil)
    cil.mkdir(parents=True)
    shutil.copy2(exe, cil / "logicflow.exe")
    shutil.copy2(licence, cil / "LICENSE.txt")
    shutil.copy2(readme, cil / "README.md")
    (cil / "AppxManifest.xml").write_text(
        manifest(nazev, vydavatel, vydavatel_zobrazeny, store_verze(verze), arch),
        encoding="utf-8")
    if s_ikonami:
        ikony(cil)


def test():
    """Kontrola čísla verze, manifestu a (je-li Pillow) ikon na ukázkových datech.

    [en] Check of the version number, the manifest and (if Pillow is present) the icons on sample data.
    """
    assert store_verze("0.4.0") == "1.4.0.0"
    assert store_verze("v0.5.12") == "1.5.12.0"
    assert store_verze("1.0.0") == "2.0.0.0"
    for zla in ("0.4", "x.y.z", "0.4.0.1", "70000.0.0"):
        try:
            store_verze(zla)
        except SystemExit:
            continue
        raise AssertionError(f"{zla} měla být odmítnuta")
    xml = manifest('Test.LogicFlow', 'CN=Test, O="Q"', "Jméno & spol.", "1.4.0.0", "x64")
    koren = ET.fromstring(xml)
    ident = next(e for e in koren.iter() if e.tag.endswith("Identity"))
    assert ident.get("Publisher") == 'CN=Test, O="Q"' and ident.get("Version") == "1.4.0.0"
    try:
        import PIL  # noqa: F401
    except ImportError:
        print("Pillow chybí – ikony se nekontrolují / [en] Pillow missing – icons not checked")
        print("msix.py: v pořádku")
        return
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        (t / "logicflow.exe").write_bytes(b"MZ")
        (t / "LICENSE").write_text("MIT")
        (t / "README.md").write_text("# x")
        rozlozeni(t / "r", t / "logicflow.exe", "arm64", "0.4.0", t / "LICENSE", t / "README.md",
                  "Test.LogicFlow", "CN=Test", "Test")
        nazvy = {p.name for p in (t / "r" / "Assets").iterdir()}
        text = (t / "r" / "AppxManifest.xml").read_text(encoding="utf-8")
        for odkaz in set(re.findall(r"Assets\\([A-Za-z0-9x]+)\.png", text)):
            assert any(n.startswith(odkaz + ".") for n in nazvy), f"chybí obrázek {odkaz}"
        assert (t / "r" / "logicflow.exe").read_bytes() == b"MZ"
    print("msix.py: v pořádku")


def main():
    """Zpracuje příkazovou řádku.

    [en] Handles the command line.
    """
    if sys.argv[1:2] == ["test"]:
        test()
    elif sys.argv[1:2] == ["store-verze"] and len(sys.argv) == 3:
        print(store_verze(sys.argv[2]))
    elif sys.argv[1:2] == ["rozlozeni"]:
        p = argparse.ArgumentParser(prog="msix.py rozlozeni")
        p.add_argument("--slozka", required=True)
        p.add_argument("--exe", required=True)
        p.add_argument("--arch", required=True, choices=["x64", "arm64"])
        p.add_argument("--verze", required=True, help="verze programu X.Y.Z (nebo tag vX.Y.Z)")
        p.add_argument("--licence", required=True)
        p.add_argument("--readme", required=True)
        p.add_argument("--identity-name", required=True)
        p.add_argument("--publisher", required=True)
        p.add_argument("--publisher-display", required=True)
        a = p.parse_args(sys.argv[2:])
        rozlozeni(a.slozka, a.exe, a.arch, a.verze, a.licence, a.readme,
                  a.identity_name, a.publisher, a.publisher_display)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
