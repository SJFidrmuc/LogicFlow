# Podání do Microsoft Store – ostatní kroky

Hodnoty k vyplnění v Partner Center mimo texty listingu (`listing.cs.md`, `listing.en.md`). U položek označených „ověřit“ záleží na tom, co Partner Center zrovna nabízí.

## Pricing and availability
- Cena: **zdarma**, bez zkušební verze a bez nákupů v aplikaci.
- Trhy: všechny, nebo aspoň Česko, Slovensko a anglicky mluvící země (program má české a anglické rozhraní).
- Viditelnost: veřejná; datum zveřejnění „co nejdřív po certifikaci“.

## Properties
- Kategorie: **Education (Vzdělávání)**; podkategorii vybrat podle nabídky (ověřit).
- Zásady ochrany soukromí – adresa: `https://www.logicflow-sim.cz/soukromi/` (česky) – stránka musí mít doplněný oddíl o programu (`web-texty.md`). Ve verzi ze Storu se program k síti nepřipojuje (kontrola aktualizací je vypnutá), adresu zásad ale doporučuji uvést vždy; stránka Soukromí popisuje i verzi ke stažení, která kontrolu aktualizací má.
- Web: `https://www.logicflow-sim.cz`
- Podpora: `https://github.com/SJFidrmuc/LogicFlow/issues` (případně e-mail).
- Systémové požadavky: Windows 10 verze 1809 a novější nebo Windows 11, procesor x64 nebo ARM64, grafika s OpenGL (program vykresluje přes OpenGL).
- Zařízení: pouze počítač (Windows.Desktop); program není určený pro dotykové ovládání na telefonu ani konzoli.

## Age ratings (dotazník IARC)
Program neobsahuje násilí, sexuální obsah, hazard, vulgární jazyk, drogy ani obsah vytvářený uživateli a nenabízí komunikaci mezi uživateli, sdílení polohy ani nákupy. Na všechny otázky odpovědět **Ne**. Kategorie aplikace: nástroj / vzdělávání (podle nabídky). Očekávané hodnocení: nejnižší věková skupina (PEGI 3 / Everyone).

## Packages
Nahrát obě balíčky z vydání: `LogicFlow-X.Y.Z-ms-store-x64.msix` a `…-arm64.msix`. Podepisovat nemusíte, Store podepíše sám. Verze balíčku je o jedničku vyšší hlavní číslo než verze programu (0.4.0 → 1.4.0.0).

## Poznámky pro certifikaci (Submission options → Notes for certification, anglicky)
```
LogicFlow is a free, open-source logic circuit simulator for teaching digital electronics (source: https://github.com/SJFidrmuc/LogicFlow, MIT licence). No account or sign-in is needed.

How to test:
1. Start the app. A splash screen appears for about a second and a half.
2. Press Shift+A in the schematic area and add a few gates, switches and an LED from the menu, then connect the pins by dragging from a pin to another pin.
3. Press F5 to start the simulation: the schematic locks and clicking a switch changes the LED. Press Esc to return to editing.
4. File > Export image saves the schematic as PNG or SVG. Help (F1) opens the built-in help.

Restricted capability runFullTrust: LogicFlow is a classic Win32 desktop program written in Rust. It opens and saves circuit files (.logicflow) and component libraries (.lflib) in any folder the user chooses, including network folders in schools, which is why it runs as a full-trust desktop app. It registers the file types .logicflow and .lflib.

Network use: none in the Store version. The downloadable version checks for updates once a day, but when the app runs from the Store package (it detects the WindowsApps folder) the check is switched off and its menu item and setting are hidden; the Store handles updates.

Dependency: Microsoft.VCLibs.140.00.UWPDesktop (the program uses the dynamic Visual C++ runtime).
```
(Kroky 2–4 jsou psané podle ovládání z přehledu změn; před odesláním je projděte na nainstalovaném programu a případně upravte názvy nabídek.)

## Známá rizika certifikace
- **Kontrola aktualizací** je ve verzi ze Storu vypnutá (program pozná složku `WindowsApps`), takže aplikace z obchodu nenabízí aktualizace mimo Store. Platí od verze 0.4.1 (balíček 1.4.1.0); starší balíčky ji ještě mají.
- **Plná důvěra (runFullTrust)** vyžaduje zdůvodnění – je v poznámkách výše.
- Jazyky balíčku: cs-CZ a en-US; listing vyplnit v obou.
