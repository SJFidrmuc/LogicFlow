# Podklady pro Microsoft Store

Texty a obrázky k podání LogicFlow do Microsoft Store (Partner Center). Balíčky `.msix` vznikají samy ve vydání (workflow `ms-store.yml`, `scripts/msix.py`); tady jsou věci, které se do Partner Center vyplňují ručně.

| Soubor | K čemu |
| --- | --- |
| `listing.cs.md`, `listing.en.md` | Store listing: popis, novinky, funkce, klíčová slova, copyright – česky a anglicky (každé pole má uvedený limit Partner Center) |
| `podani.md` | ostatní kroky podání: kategorie, cena, věkové hodnocení, vlastnosti, poznámky pro certifikaci, odkazy |
| `web-texty.md` | texty pro web: aktualita, doplnění stránek Soukromí a Stáhnout |
| `loga/` | logo 300 × 300 (Store logo 1:1) a 1080 × 1080 (box art 1:1), stejná ikona jako v programu |

## Postup podání

1. Účet vývojáře a rezervace názvu v Partner Center; z **Správa produktu → Identita produktu** opsat tři hodnoty do proměnných repozitáře `MSSTORE_IDENTITY_NAME`, `MSSTORE_PUBLISHER`, `MSSTORE_PUBLISHER_DISPLAY`.
2. Vydání (nebo ručně Actions → Balíček pro Microsoft Store → Run workflow s tagem) připojí k vydání `LogicFlow-X.Y.Z-ms-store-x64.msix` a `…-arm64.msix`.
3. Nové podání: Pricing and availability → Properties → Age ratings → Packages (oba `.msix`) → Store listings (texty z `listing.*.md`, snímky, loga z `loga/`) → Submission options (poznámky z `podani.md`) → Submit.
4. Před podáním musí být na webu doplněná stránka **Soukromí** o program (`web-texty.md`) – její adresa se zadává do Properties.

## Číslo verze

Store nepřipouští verzi od nuly, proto má balíček o jedničku vyšší hlavní číslo: program 0.4.0 = balíček 1.4.0.0, 0.5.0 = 1.5.0.0, 1.0.0 = 2.0.0.0. V programu a v nápovědě zůstává číslo programu. Uživatel to uvidí: v obchodě 1.4.0.0, v okně O programu 0.4.0.

## Snímky obrazovky

Store chce aspoň jeden snímek **PNG, nejméně 1366 × 768** (doporučeno 4 a víc, nejvýš 10). Snímky v `docs/screenshots` jsou 1280 × 800 nebo starší než vydání (ve stavovém řádku mají „LogicFlow 0.3“), proto je potřeba pořídit nové ze Storu nainstalované nebo stažené verze. Doporučené scény (tmavý motiv, okno aspoň 1366 × 768, u Windows např. Win+Shift+S):

1. Návrh: dekadický čítač s BCD dekodérem a sedmisegmentovkou (hierarchie vlevo, knihovna součástek, vlastnosti vpravo).
2. Simulace: čítač a časový diagram.
3. Pravdivostní tabulka (Analýza).
4. Světlý motiv se schématem (pro projektor).
5. Podobvody a funkční bloky.

Pojmenovat `snimek-1-navrh.png` atd. a uložit do `docs/store/snimky/` (pak se dají použít i na webu).
