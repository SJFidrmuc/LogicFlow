# LogicFlow

Simulátor logických obvodů pro výuku číslicové techniky. Moderní nástupce programu DigitalWorks: česky, s rozhraním ve stylu Blenderu, pro Windows, macOS, Linux i Raspberry Pi.

**Webová stránka projektu: [www.logicflow-sim.cz](https://www.logicflow-sim.cz)**

![Čítač 0–7 z klopných obvodů T v pracovní ploše Simulace](docs/screenshots/simulace.png)

> **Stav:** verze 0.4.0 (milník M4). Kreslení obvodů z hradel, klopných obvodů, funkčních bloků (čítače, registry, multiplexory, dekodéry…) a podobvodů, simulace v reálném čase s krokováním, časový diagram, pravdivostní tabulka, evropské i americké značky; režim úprav a simulace, kontextová nabídka a schránka, knihovny prvků, světlý motiv, export obrázku, jazykové balíčky, kontrola aktualizací a nápověda z Markdownu.

## Stažení

Hotové programy jsou na stránce **[Releases → nejnovější verze](https://github.com/SJFidrmuc/LogicFlow/releases/latest)** (bez přihlášení, bez instalace).

| Systém | Soubor |
| --- | --- |
| Windows (běžné PC) | `LogicFlow-…-windows-x64.zip` |
| Windows na procesoru ARM | `LogicFlow-…-windows-arm64.zip` |
| macOS (Apple M1 a novější) | `LogicFlow-…-macos-arm64.tar.gz` |
| macOS (Intel) | `LogicFlow-…-macos-x64.tar.gz` |
| Linux (PC) | `LogicFlow-…-linux-x64.tar.gz` |
| Raspberry Pi 4 a 5 (64bitový Raspberry Pi OS) | `LogicFlow-…-raspberry-pi-arm64.tar.gz` |

- **Windows:** rozbalte ZIP a spusťte `logicflow.exe`. Pokud Windows zobrazí varování, viz [níže](#windows-hlásí-nebezpečnou-aplikaci).
- **Linux a Raspberry Pi:** `tar -xzf LogicFlow-…tar.gz`, pak `./logicflow` ve vzniklé složce.
- **macOS:** po rozbalení při prvním spuštění klikněte na `logicflow` pravým tlačítkem → Otevřít (program zatím není podepsaný).

**Starší verze:** [archiv verzí](https://sjfidrmuc.github.io/LogicFlow/vydani/) – tabulka všech vydání pro všechny platformy s odkazy ke stažení.

**Průběžné sestavení:** [Průběžné sestavení (main)](https://github.com/SJFidrmuc/LogicFlow/releases/tag/prubezne) – aktuální stav vývoje, přepisuje se po každé změně. Je na vyzkoušení novinek, ne do výuky; balíčky se jmenují `LogicFlow-prubezne-…` a obsahují i soubor `SESTAVENI.txt` s číslem commitu.

## Co umí

- **Kreslení schémat** – součástky se přidávají přes Shift+A nebo z knihovny, vodiče se kreslí tažením z vývodu. Vodiče se při přesunu součástky samy přepojí.
- **Součástky** – přepínač, tlačítko, konstanty 0 a 1, generátor hodin (0,1–100 Hz, rychlost simulace ×0,1–×10), hradla BUF, NOT, AND, OR, NAND, NOR, XOR, XNOR (2–8 vstupů), LED, sedmisegmentovka a hex displej.
- **Značky** podle ČSN EN 60617-12 (obdélníkové, negace indikátorem negace), nebo po přepnutí v nabídce Zobrazit → Značky americké tvarové značky podle ANSI/IEEE Std 91. Volba se ukládá jako osobní nastavení, ne do souboru obvodu.
- **Klopné obvody** RS, D řízený úrovní, D, JK a T řízené náběžnou nebo sestupnou hranou, s výstupy Q a Q̄ a volitelným počátečním stavem.
- **Funkční bloky** – multiplexor, dekodér (demultiplexor), prioritní kodér, sčítačka, komparátor, převodník BCD na 7 segmentů, čítač nahoru/dolů, registr a posuvný registr s nastavitelným počtem bitů.
- **Podobvody** – libovolný obvod jde použít jako blok v jiném obvodu (vstupy jsou jeho přepínače, výstupy LED). Tab otevře podobvod a vrátí se zpět jako skupiny uzlů v Blenderu. Simulace zachovává zpoždění hradel i uvnitř podobvodů.
- **Událostní simulace** se zpožděním hradel a hodnotami 0, 1, X (neurčitá, kolize) a Z (nepřipojeno). Simulátor pozná kmitající obvod a obvody s pamětí (klopný obvod z hradel) si pamatují stav i po úpravě schématu.
- **Režim úprav a režim simulace** – F5 (nebo plocha Simulace) zamkne schéma, fungují jen ovládací prvky a nastavení hodin; Esc vrátí k úpravám a stav obvodu zůstane.
- **Kontextová nabídka** na pravém tlačítku podle místa kliknutí (součástka, vodič, výběr, prázdné místo) se zkratkami u položek.
- **Krokování** – v režimu simulace se šipkou vpravo provádí jeden takt; je vidět, jak signál prochází hradly.
- **Časový diagram** vstupů a výstupů a **pravdivostní tabulka** spočítaná simulací všech kombinací vstupů.
- **Soubory** `.logicflow` (čitelný JSON), vlastní prohlížeč souborů, Zpět/Znovu, vestavěné příklady (hradla, poloviční sčítačka, klopný obvod RS z hradel, klopný obvod D s hodinami, čítač 0–7, posuvný registr, multiplexor 4:1, dekadický čítač se sedmisegmentovkou, úplná sčítačka ze dvou podobvodů).
- Okno rozdělené na **oblasti** a **pracovní plochy** (Návrh, Simulace, Analýza, Paměť) jako v Blenderu. Oblasti jde rozdělovat a zavírat (nabídka **Oblast** v záhlaví nebo pravé tlačítko na záhlaví) a v každé zvolit typ editoru.
- **Nápověda** v aplikaci (F1 nebo nabídka Nápověda) – postup pro první obvod, popis ovládání, součástek, simulace a klávesových zkratek. Nápovědu jde zobrazit i jako oblast vedle schématu.
- Čeština a angličtina; vestavěná je i němčina, francouzština, polština, maďarština a ruština (strojový překlad) a další jazyky jdou přidat souborem `.ftl`.

| Návrh | Analýza |
| --- | --- |
| ![Nabídka Shift+A](docs/screenshots/navrh.png) | ![Pravdivostní tabulka poloviční sčítačky](docs/screenshots/analyza.png) |

| Funkční bloky | Podobvody |
| --- | --- |
| ![Dekadický čítač se sedmisegmentovkou](docs/screenshots/bloky.png) | ![Úplná sčítačka ze dvou podobvodů](docs/screenshots/podobvody.png) |

## Ovládání

| Klávesa / myš | Akce |
| --- | --- |
| F1 | nápověda |
| Shift+A | nabídka Přidat součástku |
| tažení z vývodu (Ctrl+tažení odkudkoli) | nakreslit vodič |
| klik pravým tlačítkem | kontextová nabídka podle místa |
| F5 / Esc (Shift+F5) | režim simulace (schéma zamčené) / zpět k úpravám, stav obvodu zůstane |
| klik na přepínač / držení tlačítka | změna vstupu v simulaci (v režimu úprav dvojklik) |
| klik, Shift+klik, tažení v prázdném místě | výběr, přidání do výběru, výběr obdélníkem |
| tažení součástky, G | přesun výběru |
| R | otočit o 90° (i při umisťování) |
| X, Delete | smazat výběr |
| Shift+D | duplikovat výběr |
| Ctrl+C, Ctrl+X, Ctrl+V | kopírovat, vyjmout, vložit (i mezi listy a okny, s podobvody) |
| A / Alt+A | vybrat vše / zrušit výběr |
| Tab | otevřít vybraný podobvod / zpět o úroveň výš |
| kolečko, prostřední tlačítko, Home | zoom, posun, celé schéma |
| mezerník, šipka vpravo | spustit / pozastavit / pokračovat, jeden takt |
| Ctrl+R | restartovat simulaci (klopné obvody do počátečního stavu) |
| Ctrl+Z, Ctrl+Shift+Z (Ctrl+Y) | zpět, znovu |
| Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S | nový, otevřít, uložit, uložit jako |
| Ctrl+PageUp / PageDown | předchozí / další pracovní plocha |

## Windows hlásí „nebezpečnou“ aplikaci

Program zatím není digitálně podepsaný, proto ho Windows SmartScreen po stažení označí jako nerozpoznanou aplikaci. Zdrojový kód je veřejný a soubory sestavuje automaticky GitHub.

1. V okně *Systém Windows ochránil váš počítač* klikněte na **Další informace** a pak na **Přesto spustit**.
2. Aby se upozornění neopakovalo: před rozbalením klikněte na stažený ZIP pravým tlačítkem → **Vlastnosti** → zaškrtněte **Odblokovat** → OK.

Ve škole může program povolit správce sítě pro všechny počítače najednou. Podepsaná verze (SignPath Foundation nebo Microsoft Store) je v plánu.

## Plán

Co přinesla která verze a co se chystá: **[přehled změn a plán vývoje](CHANGELOG.md)** ([English](CHANGELOG.en.md)).

| Verze | Obsah | Termín (orientačně) |
| --- | --- | --- |
| ~~0.1~~ | kreslení schémat, hradla, přepínače, LED, ukládání | hotovo |
| ~~0.2~~ | klopné obvody, generátor hodin, nápověda – připraveno na pilot ve třídě | hotovo |
| ~~0.3~~ | podobvody, funkční bloky (čítače, registry, MUX, dekodéry…), sedmisegmentovka, americké značky | hotovo |
| ~~0.4~~ | režim simulace, kontextová nabídka a schránka, napájení VCC/GND, knihovny prvků a vnitřní zapojení funkčních bloků, barva LED, soubor s nastavením, jazykové balíčky, světlý motiv, export obrázku, nápověda v Markdownu i v programu | hotovo |
| 0.5 | sběrnice 1–64 bitů, edice Škola pro učebny, rozvinutí schématu až na hradla a klopné obvody, podepsané aktualizace a knihovny z GitHubu, program LogicFlow Klíče pro správu klíčů, vestavěné jazyky němčina, francouzština, polština, maďarština a ruština (strojový překlad) | 2027 |
| 1.0 | paměti ROM, RAM, EEPROM, hex editor, panel nástrojů, plošky rozhraní podobvodu s indikátory LED na značce a návěští sítí, maticová klávesnice a bodová matice LED, barva segmentů zobrazovačů, podpisy učitelů (edice Škola), instalátor a balíček pro Microsoft Store | 2027 |
| 1.1 | export do VHDL | 2027 |
| 1.2 | obvody 74xx (TTL i CMOS 74HC/HCT) a řady 4000, tlačítko se dvěma vývody a pull-up, příručka, vzorové úlohy | 2027 |
| 1.3 | verze pro výuku, odkaz Podpořit vývoj | 09/2027 |

## Sestavení ze zdrojového kódu

Potřebujete [Rust](https://rustup.rs) 1.95 nebo novější.

```sh
git clone https://github.com/SJFidrmuc/LogicFlow
cd LogicFlow
cargo run --release
```

Soubor obvodu jde otevřít i z příkazové řádky: `logicflow muj-obvod.logicflow`. Testy: `cargo test --workspace`.

### Raspberry Pi

Podporované jsou Raspberry Pi 4 a 5 s 64bitovým Raspberry Pi OS (Debian 13 „Trixie“). Hotový program je ke stažení na stránce Releases (viz Stažení); sestavuje se v Debianu 13, aby odpovídal knihovnám Raspberry Pi OS. Vyzkoušeno na Raspberry Pi 400 se 4 GB paměti (včetně průběžného sestavení z `main`).

### Nápověda

Nápověda se píše v Markdownu ve složce [`docs/napoveda`](docs/napoveda) (česky a anglicky) a sestavuje se nástrojem [mdBook](https://rust-lang.github.io/mdBook/). Náhled: `mdbook serve docs/napoveda/cs --open`. Jak psát a jak pořizovat snímky obrazovky, popisuje [docs/napoveda/README.md](docs/napoveda/README.md). Postup vývoje je v [CONTRIBUTING.md](CONTRIBUTING.md).

### Vydání nové verze

Postup je v [CONTRIBUTING.md → Přehled změn a vydání nové verze](CONTRIBUTING.md#vydání-nové-verze): pull request se zvýšením verze a zápisem do přehledu změn, sloučení do `main`, pak na GitHubu *Releases → Draft a new release* s **novým** tagem `vX.Y.Z` (cíl *main*) a *Publish release*. Workflow *Vydání* ověří verzi a přehled změn, během několika minut sestaví program pro všech šest platforem a nápovědu v HTML, připojí je k vydání a prázdný popis vydání doplní z přehledu změn. Nápověda se může zároveň zveřejnit na webu (GitHub Pages) – postup zapnutí je v `.github/workflows/release.yml`.

## Struktura projektu

![Struktura aplikace a tok dat](docs/architektura.svg)

Diagram [`docs/architektura.svg`](docs/architektura.svg) ukazuje moduly aplikace, stav projektu, jádro se simulátorem a to, kudy tečou data při úpravě schématu, přepnutí vstupu, běhu simulace, kreslení a ukládání.

| Složka | Obsah |
| --- | --- |
| `crates/logicflow-core` | jádro bez grafického rozhraní: model obvodu, netlist, událostní simulátor, formát souboru |
| `crates/logicflow-vzhled` | společný vzhled: motivy, barvy a písma (používá i program LogicFlow Klíče) |
| `crates/logicflow-podpis` | podpisy a certifikáty: ověření podpisů Ed25519 (Minisign), certifikáty, seznam odvolaných klíčů, otisk klíče; podepisování za volbou `podepisovani` |
| `crates/logicflow` | aplikace: okno, oblasti, editor schématu, panely, překlady |
| `docs/napoveda` | nápověda v Markdownu (cs, en), obrázky a obvody pro snímky |
| `docs/formaty` | specifikace souborů `.logicflow` a `.lflib` (cs, en), JSON Schema, historie a kompatibilita verzí; od 0.5.0 i podpisy a certifikáty |
| `docs/knihovny` | výuková knihovna, vnitřní zapojení funkčních bloků a vzorová knihovna prvků |
| `docs/architektura.svg` | diagram struktury aplikace a toku dat |
| `docs/screenshots` | snímky obrazovky pro README |
| `scripts` | pomocné skripty (snímky obrazovky pro nápovědu, kontrola a export dvojjazyčných komentářů, kontrola přehledu změn a dokumentace formátů) |
| `.github/workflows` | automatické sestavení a testy pro 6 platforem, nápověda, vydání |

## Licence

[MIT](LICENSE) © 2026 Mgr. Stanislav Jan Fidrmuc
