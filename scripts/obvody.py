#!/usr/bin/env python3
"""Pokrytí online knihovny obvodů (repozitář LogicFlow-obvody) obsahem programu.

Každý příklad programu (Soubor → Příklady, crates/logicflow/src/examples.rs)
a každý prvek vestavěných knihoven programu (docs/knihovny/*.lflib vložené
v crates/logicflow/src/libraries.rs) má mít v online knihovně svůj obvod.
Původ obvodu je v jeho info.toml: `prvky = ["<uid>", …]` a `priklad = "<název>"`.

Příkazy:
  kontrola [--obvody SLOŽKA] [--prisne]
              vypíše příklady a prvky, které v online knihovně chybí. Bez
              --obvody si knihovnu stáhne (git clone do target/logicflow-obvody).
              V GitHub Actions je výsledek upozornění (::warning::); --prisne
              skončí chybou (pro ruční kontrolu před vydáním).

Postup při chybějících obvodech: CONTRIBUTING.md → Kdy je změna hotová
(a CONTRIBUTING.md repozitáře LogicFlow-obvody → Pro správce).

[en] Coverage of the online circuit library (repository LogicFlow-obvody) by the
content of the program.

Every program example (File → Examples, crates/logicflow/src/examples.rs) and every
item of the program's built-in libraries (docs/knihovny/*.lflib embedded in
crates/logicflow/src/libraries.rs) should have its circuit in the online library.
The origin of a circuit is in its info.toml: `prvky = ["<uid>", …]` and
`priklad = "<name>"`.

Commands:
  kontrola [--obvody FOLDER] [--prisne]
              lists examples and items missing in the online library. Without
              --obvody it downloads the library (git clone into
              target/logicflow-obvody). In GitHub Actions the result is a warning
              (::warning::); --prisne fails (for a manual check before a release).
"""

import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

# Kořen repozitáře programu.
# [en] Root of the program repository.
KOREN = Path(__file__).resolve().parent.parent

# Adresa online knihovny obvodů.
# [en] Address of the online circuit library.
OBVODY_URL = "https://github.com/SJFidrmuc/LogicFlow-obvody"


def vestavene_knihovny():
    """Cesty k vestavěným knihovnám podle include_str! v libraries.rs (bez testů).

    [en] Paths to the built-in libraries according to include_str! in libraries.rs
    (without tests).
    """
    text = (KOREN / "crates/logicflow/src/libraries.rs").read_text(encoding="utf-8")
    # Jen konstanty (const …: &str = include_str!), ne vzory v testech.
    # [en] Only constants (const …: &str = include_str!), not samples in tests.
    cesty = re.findall(r'const \w+: &str = include_str!\("\.\./\.\./\.\./(docs/knihovny/[^"]+\.lflib)"\)', text)
    return [KOREN / c for c in cesty]


def prvky_programu():
    """Prvky vestavěných knihoven: seznam (uid, název, knihovna).

    [en] Items of the built-in libraries: list of (uid, name, library).
    """
    vysledek = []
    for cesta in vestavene_knihovny():
        knihovna = json.loads(cesta.read_text(encoding="utf-8"))
        nazev = knihovna["library"]["name"]
        for prvek in knihovna["items"]:
            vysledek.append((prvek["uid"].lower(), prvek["name"], nazev))
    return vysledek


def priklady_programu():
    """Názvy příkladů programu (pole name ve výčtu příkladů v examples.rs).

    [en] Names of the program examples (the name field in the list of examples in examples.rs).
    """
    text = (KOREN / "crates/logicflow/src/examples.rs").read_text(encoding="utf-8")
    return re.findall(r'Example \{\s*name: "([^"]+)",', text)


def online_knihovna(slozka):
    """Původ obvodů online knihovny: (množina uid, množina názvů příkladů).

    [en] Origin of the online library circuits: (set of uids, set of example names).
    """
    uid, priklady = set(), set()
    for info in sorted(Path(slozka).glob("obvody/*/*/info.toml")):
        data = tomllib.loads(info.read_text(encoding="utf-8"))
        uid.update(u.lower() for u in data.get("prvky", []))
        if data.get("priklad"):
            priklady.add(data["priklad"])
    return uid, priklady


def stahni():
    """Stáhne online knihovnu do target/logicflow-obvody (nebo ji aktualizuje).

    [en] Downloads the online library into target/logicflow-obvody (or updates it).
    """
    cil = KOREN / "target/logicflow-obvody"
    if (cil / ".git").is_dir():
        subprocess.run(["git", "-C", str(cil), "pull", "--quiet", "--ff-only"], check=True)
    else:
        cil.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "clone", "--quiet", "--depth", "1", OBVODY_URL, str(cil)], check=True)
    return cil


def kontrola(argumenty):
    """Vypíše, co z programu v online knihovně chybí. Vrací návratový kód.

    [en] Lists what of the program is missing in the online library. Returns the exit code.
    """
    prisne = "--prisne" in argumenty
    if "--obvody" in argumenty:
        slozka = Path(argumenty[argumenty.index("--obvody") + 1])
    else:
        slozka = stahni()
    uid, priklady = online_knihovna(slozka)
    chybi_prvky = [p for p in prvky_programu() if p[0] not in uid]
    chybi_priklady = [p for p in priklady_programu() if p not in priklady]
    radky = [f"příklad „{p}“" for p in chybi_priklady]
    radky += [f"prvek „{n}“ ({k}, {u})" for u, n, k in chybi_prvky]
    if not radky:
        print(
            f"Online knihovna obvodů: v pořádku – {len(priklady_programu())} příkladů "
            f"a {len(prvky_programu())} prvků knihoven programu má svůj obvod. / [en] OK."
        )
        return 0
    zprava = (
        f"V online knihovně obvodů (LogicFlow-obvody) chybí {len(radky)} obvodů z programu – "
        "doplňte je pull requestem tam (CONTRIBUTING.md → Kdy je změna hotová). "
        "/ [en] Circuits from the program missing in the online library."
    )
    print(zprava)
    for r in radky:
        print(f"  - {r}")
    if os.environ.get("GITHUB_ACTIONS"):
        # Jedno souhrnné upozornění; seznam je ve výpisu kroku.
        # [en] One summary warning; the list is in the step log.
        print(f"::warning title=Online knihovna obvodů::{zprava}")
    return 1 if prisne else 0


def main():
    """Spuštění z příkazové řádky.

    [en] Command line entry point.
    """
    if len(sys.argv) < 2 or sys.argv[1] != "kontrola":
        print(__doc__)
        return 2
    return kontrola(sys.argv[2:])


if __name__ == "__main__":
    sys.exit(main())
