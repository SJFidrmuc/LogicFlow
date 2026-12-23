# Změny a plán vývoje LogicFlow

**Česky** · [English](CHANGELOG.en.md)

Přehled toho, co přinesla která verze a co se chystá do dalších. Nejnovější verze je nahoře, plán dalších verzí je na konci.

- **Nevydáno** – změny už sloučené do `main` (nebo připravené v pull requestu), které vyjdou v příští verzi. Každý pull request, který mění něco viditelného nebo důležitého, sem připíše řádek česky i anglicky.
- **Při vydání verze** se sekce Nevydáno přejmenuje na číslo verze s datem a založí se nová prázdná. Plán dalších verzí se upraví podle skutečnosti. Postup je v [CONTRIBUTING.md](CONTRIBUTING.md) → Vydání nové verze; dodržení hlídá `python3 scripts/zmeny.py kontrola` v CI i při vydání.

Hotové programy ke stažení: [Releases](https://github.com/SJFidrmuc/LogicFlow/releases).

## [Nevydáno]

### Přidáno
- **Balíčky pro Microsoft Store (MSIX) ve vydání:** po připojení ZIPů k vydání workflow **Balíček pro Microsoft Store** složí z téhož `logicflow.exe` balíčky `LogicFlow-X.Y.Z-ms-store-x64.msix` a `...-arm64.msix` a připojí je k vydání; slouží k nahrání do Partner Center (podepíše Microsoft). Číslo verze balíčku je jiné než programu, protože Store nepřipouští verzi od nuly a čtvrté číslo musí být 0: 0.4.0 → 1.4.0.0, 0.5.0 → 1.5.0.0, 1.0.0 → 2.0.0.0 (program zůstává beze změny). Zapíná se proměnnými `MSSTORE_*` v nastavení repozitáře; starší vydání jde dodělat ručně. Program se nemění.
- **Knihovna `logicflow-podpis` (příprava podepisování, etapa E7):** ověřování podpisů Ed25519 ve formátu Minisign, certifikáty `.lfcert` kořenového klíče, seznam odvolaných klíčů, kanonický JSON pro podpis a otisk klíče `LF-XXXX-XXXX-XXXX-XXXX-XXXX` (100 bitů). Pole `algoritmus` v certifikátu (výchozí `ed25519`) je rezerva pro pozdější jiné druhy klíčů. Jde i do WebAssembly; vytváření klíčů a podepisování je za volbou `podepisovani` a v LogicFlow se nepřekládá. Program se zatím nemění, použije ji kontrola aktualizací a program LogicFlow Klíče. Formát je v `docs/formaty/podpisy.md`.
- **Vestavěné jazyky němčina, francouzština, polština, maďarština a ruština:** balíčky `crates/logicflow/lang/<kód>/logicflow.ftl` (všech 410 textů rozhraní) se vkládají do programu při sestavení, takže jsou ve všech vydáních, a nabízejí se v nabídce Jazyk i v Nastavení. Jazyk systému se použije, je-li mezi nimi (např. německý systém spustí program německy). Soubor `<kód>.ftl` ve složce `lang` vestavěný překlad nahradí. Jde o strojový překlad bez revize rodilým mluvčím (autor `Claude (Anthropic)`); nápověda a názvy příkazů zůstávají česky.

### Změněno
- **Verze z Microsoft Storu nekontroluje aktualizace:** program to pozná podle složky `WindowsApps`, kam Windows balíčky MSIX instaluje, a v ní nespouští kontrolu nové verze na GitHubu, neukazuje položku Nápověda → Zkontrolovat aktualizace… ani volbu v Nastavení (místo ní je poznámka, že aktualizuje obchod). Ostatní verze se nemění.
- **Simulátor ukládá hodnoty signálů ve vektorovém typu `Signal` (příprava sběrnic, etapa E2):** šířka je zatím všude 1 a chování se nemění (kontroluje to test zlatých stop na všech obvodech knihoven a nápovědy). Vyhodnocení hradel, veřejné rozhraní a formát souboru zůstávají skalární. Měření rychlosti: asi o 7 % pomalejší (123–130 → 134–139 ns na událost); informativní test `rychlost_simulace` se spouští ručně.
- **Síť má šířku odvozenou z vývodů (příprava sběrnic, etapa E3, 1. část):** jádro určí šířku každé sítě v bitech a nahlásí síť, na které se potkají vývody různé šířky (`Simulator::has_width_conflict`, `wire_width_conflict`); taková síť se simuluje jako samé X a zbytek obvodu běží dál. Zatím mají všechny vývody šířku 1, takže se ve fungování ani v souborech nic nemění; širší vývody přinesou až rozdělovač, slučovač a třístavový budič v další části.
- **Funkční bloky se sběrnicovými vývody a časový diagram se sběrnicí (příprava sběrnic, etapa E4, 3. část):** ve Vlastnostech bloku je volba **Vývody jako sběrnice** – vývody téhož názvu (A0–A3, Q0–Q3, …) se sloučí do jednoho vývodu o šířce skupiny (A[4], Q[4], …), chování bloku se nemění. Časový diagram zaznamenává i sběrnice (vstup s číslem, logická sonda, hex displej se sběrnicí): pruh s hodnotou v hex, neurčité bity jako X, kliknutím na název se rozbalí řádky bitů. Formát souboru má nový `type` `block_bus` od 0.5.0 (`docs/formaty`); starší verze takový soubor odmítnou. Tím je etapa E4 hotová.
- **Sběrnicové vstupy a výstupy (příprava sběrnic, etapa E4, 2. část):** nové prvky **Vstup s číslem** (výstup 1–64 bitů, číslo se zadává kliknutím v simulaci nebo ve Vlastnostech jako hex / binárně / dekadicky), **Hex klávesnice** (kláves 0–F, výstup Y = kód poslední klávesy, K = stisk), **Hex displej (sběrnice)** (vstup 1–32 bitů, číslice po čtveřicích, X a Z se označí) a **Logická sonda** (vstup 1–64 bitů, hex i binárně). Formát souboru má čtyři nové `type` od 0.5.0 (`docs/formaty`); starší verze takový soubor odmítnou. Zbývá časový diagram se sběrnicí a funkční bloky se sběrnicovými vývody (3. část).
- **Sběrnice na schématu (příprava sběrnic, etapa E4, 1. část):** sběrnice (síť širší než 1 bit) se kreslí silnější čarou obarvenou podle bitů a uprostřed nejdelšího vodiče má hodnotu v šestnáctkové soustavě (X a Z po čtveřicích); nesouhlas šířek vývodů podbarví síť oranžově, kolize 0 proti 1 červeně; Vlastnosti vodiče ukážou hodnotu se šířkou a chybu. Nabídka Shift+A má kategorii **Sběrnice** (Rozdělovač, Slučovač, Třístavový budič), jejichž skupiny bitů a šířku nastavíte ve Vlastnostech. Nápověda popisuje sběrnice v kapitole Součástky. Další části: vstup s číslem, hex klávesnice, sonda, funkční bloky a časový diagram se sběrnicí.
- **Sběrnicové součástky Rozdělovač, Slučovač a Třístavový budič (příprava sběrnic, etapa E3, 2. část):** nové druhy `splitter` a `merger` s volitelnými skupinami šířek (např. 8 → 4 + 4 nebo 1 + 7) a `tristate` s nastavitelnou šířkou; dva budiče na jedné síti se skládají po bitech (Z se přepíše, shodné hodnoty drží, 0 proti 1 dá kolizi X). Formát souboru se rozšířil o tyto tři `type` (od 0.5.0, popsáno v `docs/formaty`); starší verze takový soubor odmítnou. Rozhraní pro ně zatím kreslí jen obdélník, plnou podporu (katalog, vlastnosti, hex hodnoty, nápověda) přinese etapa E4.
- **Motivy a barvy rozhraní jsou v samostatné knihovně `logicflow-vzhled`** (dosud `theme.rs` v aplikaci): vzhled programu se nemění, přesun je příprava na program LogicFlow Klíče, který bude mít stejný vzhled. Součástí knihovny je i test záložního písma.
- **Snímky v nápovědě z verze 0.4:** úvodní obrazovka (ukazovala „verze 0.3.1“), okno s popisky oblastí, simulace s časovým diagramem, pravdivostní tabulka, funkční bloky, podobvody a Vlastnosti klopného obvodu odpovídají vzhledu 0.4 (režim simulace, napájení VCC/GND v knihovně, nový stavový řádek).
- **Semafor ve výukové knihovně má barevná světla:** LED L1 červená, L2 žlutá (oranžová), L3 zelená. Sestavovač knihovny umí výstup s barvou LED (`vystup_barva`).

### Opraveno
- **Ikona programu ve Windows:** soubor `logicflow.exe` měl ikonu jen v okně a na hlavním panelu, v Průzkumníku, na ploše a v seznamu úloh ne. Ikona (zelený průběh na tmavém čtverci) je nově vložená přímo v programu spolu s údaji o verzi (Vlastnosti → Podrobnosti). Soubor s ikonou vzniká skriptem `scripts/ikona.py`.

## [0.4.0] – 2026-12-04

### Přidáno
- **Jazykové balíčky – nabídka a šablona:** nalezené jazyky jsou v nabídce Zobrazit → Jazyk i v Nastavení (název jazyka a autor překladu z hlavičky souboru); v Nastavení tlačítka Otevřít složku jazyků, Načíst jazyky znovu a Uložit šablonu překladu, výpis chyb v souborech balíčků. Zvolený načtený jazyk má vpravo nahoře vlastní tlačítko s kódem.
- **Jazykové balíčky – načítání:** soubory `<kód jazyka>.ftl` ve složce `lang` vedle souboru s nastavením (např. `uk.ftl`) se při spuštění načtou jako další jazyky; chybějící texty se berou z češtiny, tvary čísel řídí jazyk balíčku a jazyk systému se použije, je-li pro něj balíček. Zatím se jazyk volí klíčem `jazyk` v `logicflow.toml`, nabídka přijde v další změně; nápověda a názvy příkazů zůstávají česky. Připravené jsou i šablona překladu a seznam jazyků pro nabídku Jazyk.
- **Nápověda v programu přímo z Markdownu:** okno F1 i oblast Nápověda zobrazují stejný text jako nápověda na webu (soubory `docs/napoveda` se vloží do programu při sestavení). Nově s obrázky, tabulkami a odkazy mezi kapitolami (odkaz na web se otevře v prohlížeči); položka Nápověda → Windows hlásí nebezpečnou aplikaci otevře rovnou odpověď v Častých otázkách. Ručně opisovaná nápověda v kódu zmizela, nápověda se píše jen jednou.
- **Knihovna prvků jako dokument** (Soubor → Nová knihovna / Otevřít knihovnu…, v Knihovně součástek tlačítko Upravit knihovnu u osobní a zapisovatelné sdílené knihovny): prvky jsou listy v Hierarchii a upravují se stejně jako podobvody (Tab, simulace, pravdivostní tabulka); okna Vlastnosti prvku… (kategorie, popis, překlad, autor, licence, verze, identita) a Vlastnosti knihovny…; zkušební plocha pro vyzkoušení prvků (neukládá se). Ctrl+S uloží `.lflib` – změněný prvek dostane verzi o jedna vyšší, nezměněné si verzi nechají; uložená knihovna se hned ukáže v panelu.
- **Export podobvodu do knihovny** (Hierarchie → Exportovat do knihovny…, také pravé tlačítko na podobvodu v Hierarchii a na značce ve schématu): do osobní knihovny, do sdílené složky, která není jen pro čtení, nebo do nové osobní knihovny. Název, kategorie (vestavěná nebo vlastní), popis, anglický překlad, autor a licence z Nastavení. Použité podobvody se zapíšou s ním (beze změny se nezdvojí). Podobvod, který z vybrané knihovny pochází, jde uložit jako **novou verzi prvku**, nebo jako nový prvek; v projektu pak dostane záznam původu z této knihovny. Knihovna se zapisuje bezpečně (dočasný soubor a přejmenování) a před zápisem se znovu načte ze souboru.
- **Záznam původu prvku z knihovny:** vložený podobvod si pamatuje knihovnu, druh zdroje (vestavěná, osobní, sdílená složka) a verzi prvku; ukáže se v Hierarchii a v bublině nad podobvodem. Uloží se s projektem (pole `origin` u podobvodu) a přenese se i schránkou do jiného projektu; projekt jde otevřít i bez knihovny. Základ pro pozdější nabídku aktualizace prvku.
- **Kontrola aktualizací** (výchozí zapnutá, vypíná se v Nastavení): jednou denně při spuštění na pozadí; je-li novější verze, ukáže se po úvodní obrazovce pruh pod horní lištou – Co je nového, Stáhnout (balíček pro daný systém), Připomenout později, Přeskočit tuto verzi. Ručně Nápověda → Zkontrolovat aktualizace…. Stahuje se jen malý soubor `latest.json`, který workflow Vydání nově připojí ke každému vydání (`scripts/zmeny.py latest`); nic se neodesílá, funguje přes systémovou proxy a se systémovými certifikáty.
- **Úvodní obrazovka** při spuštění: logo, verze, popis, autor a web uprostřed okna; zmizí sama nejvýš za 1,5 s, kliknutím nebo klávesou hned, při otevření souboru se neukáže. Vypíná se v Nastavení (klíč `uvodni_obrazovka`).
- **Export obrázku schématu PNG / SVG** (Soubor → Exportovat obrázek…, Ctrl+E; pravé tlačítko na výběru → Exportovat obrázek výběru…): celé schéma nebo výběr, světlý vzhled pro dokumenty nebo podle motivu, barvy podle simulace nebo odstíny šedi pro tisk, mřížka, průhledné pozadí, PNG v rozlišení obrazovky, 150 nebo 300 DPI (s údajem o rozlišení, takže ho Word vloží ve správné velikosti); náhled a velikost v okně, **kopírování obrázku do schránky** pro Word a PowerPoint. SVG je vektor s textem jako textem; PNG se z něj vykresluje knihovnou resvg se stejnými písmy, obě podoby vypadají stejně.
- **Motiv tmavý, světlý nebo podle systému** (Zobrazit → Motiv, také v Nastavení; v souboru s nastavením klíč `motiv`). Světlý motiv pro projektor ve světlé třídě a snímky do pracovních listů: světlé plátno, tmavé obrysy, logická 1 sytě tmavě zelená a 0 světlá šedozelená, takže se liší i jasem. Volba „Podle systému“ se přepne sama se systémem. Skript `scripts/snimky-napovedy.sh` pořídí snímky i ve světlém motivu (`MOTIV=svetly`).
- **Podobvod z výběru** (Ctrl+G, kontextová nabídka, nabídka Úpravy): vybraná hradla a bloky se přesunou do nového podobvodu a na jejich místo se postaví jeho značka. Vstupy a výstupy vzniknou samy z vodičů, které z výběru vedou ven, a značka se k nim hned připojí – obvod počítá stejně jako předtím. Přepínače, tlačítka, hodiny, LED a zobrazovače zůstávají venku a dávají vývodům popisky.
- **Import hotového obvodu jako podobvodu** (Soubor → Importovat jako podobvod…, Ctrl+I): obvod ze souboru `.logicflow` se vloží do projektu jako podobvod i s podobvody, které používá, a jeho značka se umístí kliknutím. Název podle vlastností obvodu, jinak podle souboru; stejné podobvody se nezdvojují.
- **Barva LED** – červená, zelená, žlutá, modrá nebo bílá (Vlastnosti a kontextová nabídka); zhasnutá LED má tmavý odstín své barvy. **LED se dvěma vývody – anodou a katodou:** svítí jen při A = 1 a K = 0 jako skutečná dioda, hodí se pro maticová zapojení; přepíná se volbou Vývody nebo se přidá z Shift+A → Výstupy. Do pravdivostní tabulky ani do vývodů podobvodu se nepočítá.
- **Vlastnosti obvodu** (Soubor → Vlastnosti obvodu…): název, autoři, popis, licence a škola/třída se ukládají do souboru obvodu (část `info`, stejné klíče jako v online knihovně obvodů; neznámé klíče se zachovají). Nový obvod dostane autora a licenci z nastavení, uložení zapíše datum úpravy, u cizího obvodu se můžete přidat jako spoluautor. Informace jsou vidět nahoře v Hierarchii a v náhledu v okně pro otevření souboru.
- **Napájení VCC a zem GND** se značkami podle elektrotechnických schémat (logická 1 a 0, bez automatického popisku). Spojení VCC s GND je **zkrat napájení**: síť zčervená a schéma i stavový řádek ukážou hlášku, i když je zkrat uvnitř podobvodu.
- **Průběžné sestavení z větve main:** předběžné vydání „Průběžné sestavení (main)“ s balíčky pro všechny platformy se přepíše po každé změně – novinky se dají vyzkoušet bez čekání na vydání. **Archiv verzí** na webu: tabulka všech vydání × platforem s odkazy ke stažení.
- **Jemnější nastavení hodin:** frekvence posuvníkem 0,1–100 Hz (logaritmicky, s polem pro zadání čísla), periodou v ms nebo rychlými volbami; změna i za běhu simulace bez skoku fáze – hodiny navážou plynule.
- **Rychlost simulace ×0,1 až ×10** ve stavovém řádku a v nabídce Simulace; stavový řádek ukazuje simulovaný čas.
- **Krok na další hranu hodin** (Shift+šipka vpravo) a **krok o celou periodu** na další náběžnou hranu (Ctrl+šipka vpravo).
- **Schránka Ctrl+C / X / V**: kopírování vybraných součástek i s vodiči mezi nimi, vložení k ukazateli myši (vložená část se hned posouvá, klik ji položí); funguje mezi listy i mezi dvěma okny LogicFlow, použité podobvody se přenesou s sebou. Položky Kopírovat, Vyjmout a Vložit i v nabídce Úpravy a v kontextové nabídce.
- **Kontextová nabídka na pravém tlačítku** podle místa kliknutí: u součástky Přepnout, Frekvence, Počet vstupů, Strana vývodů, Počet bitů, Směr čítání, Otevřít podobvod, popisek, Otočit, Duplikovat, Přesunout, Smazat; u vodiče Vybrat / Smazat celou síť a Smazat úsek; v prázdném místě Přidat součástku sem, Vybrat vše, Celé schéma a ovládání simulace. Tažení pravým tlačítkem dál posouvá pohled. V režimu simulace jsou úpravy zašedlé.
- Pravé tlačítko i v Hierarchii (Otevřít a Smazat podobvod, Najít ve schématu) a v pravdivostní tabulce (Kopírovat jako text – do Wordu nebo tabulky po sloupcích).
- **Režim úprav a režim simulace** (jako v DigitalWorks): F5 spustí simulaci a schéma se zamkne – fungují jen přepínače, tlačítka, posun, zoom, Tab a frekvence hodin; Esc nebo Shift+F5 vrátí k úpravám a stav obvodu (klopné obvody, čítače, LED, časový diagram) zůstane. Jantarový rámeček se štítkem SIMULACE, režim ve stavovém řádku, hláška „Pro úpravy zastavte simulaci (Esc)“. Volba Simulace → Povolit úpravy za běhu simulace (výchozí vypnuto).
- Pracovní plocha **Simulace** zapíná režim simulace: přepnutím na ni se simulace spustí a schéma zamkne, odchodem z ní (nebo Esc) se zastaví a program se vrátí na předchozí plochu.
- Nabídky ukazují u každé položky klávesovou zkratku a nedostupné položky jsou zašedlé; nabídka Úpravy nově nabízí Vybrat vše, Zrušit výběr, Otočit, Smazat a Otevřít podobvod / zpět, nabídka Zobrazit přepínání pracovních ploch.
- Jednotný seznam příkazů v programu – základ pro kontextovou nabídku a panel nástrojů.
- Ctrl+Y jako druhá zkratka pro Znovu.
- Přehled změn a plánu vývoje v tomto souboru (česky a anglicky) – kontrola v CI, poznámky k vydání se z něj doplní samy.
- Komentáře ve zdrojovém kódu česky i anglicky ve všech souborech; kontrola v CI a export kopie zdrojů s komentáři jen v jednom jazyce (`scripts/komentare.py`).
- Formát knihoven prvků `.lflib` v jádře (načtení, uložení, kontrola, názvy ve více jazycích, kategorie) – základ pro knihovny ve verzi 0.4; popis formátu a vzorová knihovna v `docs/knihovny`.
- **Specifikace formátů souborů** `.logicflow` a `.lflib` ve složce `docs/formaty` (česky i anglicky, s JSON Schema): u každé součástky a pole je verze programu, od které platí, a tabulka, kterou verzí se soubor otevře; v nápovědě kapitola „Kterou verzí programu soubor otevřete“. Shodu s programem a aktuálnost při každé verzi hlídá CI (test `formaty.rs`, `scripts/formaty.py`).
- **Soubor s nastavením `logicflow.toml`** v domovské složce (Windows `%APPDATA%\LogicFlow` – s cestovním profilem se přenáší, macOS `~/Library/Application Support/LogicFlow`, Linux `~/.config/logicflow`): čitelný text s komentáři, bezpečný zápis, nečitelný soubor se odloží jako `.bak`. Dosavadní nastavení jazyka a značek se převezme. Okno **Úpravy → Nastavení…**: jazyk, značky, úpravy za běhu simulace, jméno autora, výchozí licence, složka osobních knihoven, **sdílené složky knihoven** (síť, OneDrive, kroužek; volba jen pro čtení), otevření složky s nastavením a obnovení výchozích hodnot. Složka Dokumenty se hledá přes systémové známé složky (funguje i přesměrování na síť).
- **Knihovny prvků v Knihovně součástek:** vestavěná výuková knihovna „Číslicová technika“ a osobní knihovny ze složky `Dokumenty/LogicFlow/Knihovny` (tlačítka Otevřít složku a Načíst znovu), prvky podle kategorií, hledání podle názvu i kategorie, u vybraného prvku popis, vývody, autor a licence. Prvek se vloží jako podobvod projektu (kopie) i s prvky, které používá – stejně jako Ctrl+V u ukazatele myši; názvy v jazyce rozhraní. Vadný soubor knihovny se ukáže jako chyba, program nespadne.
- **Výuková knihovna „Číslicová technika“** (`docs/knihovny/cislicova-technika.lflib`, v programu jako vestavěná knihovna): 36 hradlových zapojení běžných úloh – hradla z NAND a NOR, multiplexory, dekodér, komparátory, převodníky Grayova kódu, parita, sčítačky a odčítačky, klopné obvody RS a D, čítače (asynchronní, synchronní, BCD, nahoru/dolů), posuvný registr, Johnsonův a kruhový čítač, alarm, indikace ventilátorů a semafor; česky i anglicky, každý prvek ověřený simulací.
- **Vnitřní zapojení funkčních bloků:** Tab na bloku (nebo pravé tlačítko → Otevřít vnitřní zapojení) otevře jeho zapojení z hradel jen pro čtení – vstupy jde přepínat a simulovat, Tab jde hlouběji (čítač → klopný obvod T → klopný obvod D ze šesti NAND) a zpět, projekt zůstane beze změny; tlačítko Vložit do projektu jako podobvod ho zkopíruje jako upravitelný podobvod. Zapojení jsou ve vestavěné knihovně **„Funkční bloky – vnitřní zapojení“** (`docs/knihovny/funkcni-bloky.lflib`): všech 45 podob bloků (MUX, dekodér, kodér, sčítačka, komparátor, BCD/7SEG, čítač nahoru i dolů, registr, posuvný registr) se stejně pojmenovanými vývody, každé ověřené proti simulaci bloku.

### Opraveno
- Knihovna součástek: „Sčítačka 4bitová“ místo „Sčítačka 4bitový“.
- Ctrl+R restartuje simulaci (zkratka byla v nabídce a nápovědě, ale nefungovala).
- Klávesy nad schématem reagují jen na přesnou kombinaci (Shift+X už nemaže jako X).

### Změněno
- Do README a nápovědy (Časté otázky) doplněno, že program byl vyzkoušen na Raspberry Pi 400 se 4 GB paměti.
- Online knihovna obvodů obsahuje všechny příklady a prvky vestavěných knihoven programu; CI hlídá, že nový příklad nebo prvek knihovny má obvod i v knihovně LogicFlow-obvody (`scripts/obvody.py`).
- **Plán verzí rozdělen:** 0.4 bez sběrnic a edice Škola, ty přijdou ve 0.5; další milníky se posunuly o jednu verzi. Připravované součástky v knihovně a panel Paměť ukazují nové verze (paměti 0.6, obvody 74xx 0.8).
- Jméno autora se všude uvádí s titulem – Mgr. Stanislav Jan Fidrmuc (okno O aplikaci, licence, nápověda, knihovny, README); hlídá to test.
- V režimu úprav se přepínač přepíná dvojklikem a tlačítko stiskne druhým stiskem dvojkliku – jedno kliknutí součástku jen vybere, takže ji při přesouvání nepřepnete omylem. Hodiny v režimu úprav stojí.
- Mezerník v režimu úprav spustí simulaci, šipka vpravo z režimu úprav přejde do pozastavené simulace a udělá krok.
- Příprava na budoucí webovou verzi (iPhone, iPad, Android, Chromebook): simulační jádro bez práce se soubory a systémového času, překládá se v CI i pro WebAssembly; čas v aplikaci přes `web_time`. Chování programu se nemění.
- Workflow vydání před sestavením ověří, že tag odpovídá verzi programu a že je verze popsaná v přehledu změn.
- **Texty rozhraní jsou v souborech `.ftl`** (`crates/logicflow/lang/cs` a `en`, formát Fluent) místo tabulky v kódu; vzhled programu se nemění. Základ pro jazykové balíčky – další jazyk půjde přidat bez zásahu do kódu. Věta o vývodech, které se při vytvoření podobvodu nepodařilo připojit, nově skloňuje podle počtu („1 vývod“, „3 vývody“, „5 vývodů“).

## [0.3.1] – 2026-11-21

### Přidáno
- Nápověda se píše v Markdownu (`docs/napoveda`, česky i anglicky) a ke každému vydání se připojí jako HTML (ZIP), volitelně i na web (GitHub Pages).
- Jazyk (čeština / angličtina) a styl značek (evropské / americké) se při prvním spuštění zvolí podle systému.
- Odkaz na web projektu [www.logicflow-sim.cz](https://www.logicflow-sim.cz) v nabídce Nápověda a v okně O aplikaci.
- Diagram struktury aplikace a toku dat (`docs/architektura.svg`).

### Opraveno
- Hodiny tikají rovnoměrně podle skutečného času (dříve v klidu běžely asi třikrát pomaleji).

### Změněno
- Akce GitHubu v CI a ve vydání na Node.js 24.

## [0.3.0] – 2026-11-20

Bez samostatného vydání na GitHubu – obsah vyšel ve verzi 0.3.1.

### Přidáno
- **Funkční bloky:** multiplexor, dekodér / demultiplexor, prioritní kodér, sčítačka, komparátor, převodník BCD na 7 segmentů, čítač nahoru / dolů, registr a posuvný registr s nastavitelným počtem bitů; obdélníkové značky podle ČSN EN 60617-12.
- **Zobrazovače:** sedmisegmentovka a hex displej, volba strany vývodů.
- **Podobvody (makra):** listy projektu, rozhraní z přepínačů a LED, Tab do podobvodu a zpět, vnoření až do hloubky 16; podobvody se ukládají do souboru obvodu.
- **Americké značky** (ANSI/IEEE Std 91) přepínatelné v nabídce Zobrazit; nastavení a velikost okna se pamatují mezi spuštěními.
- Okno pro soubory: tlačítko Nová složka.
- Příklady: multiplexor 4:1, dekadický čítač se sedmisegmentovkou, úplná sčítačka z podobvodů.

### Opraveno
- Posun součástek a kreslení vodičů už nevytváří nechtěné spoje; náhled vodiče označí místa napojení.

## [0.2.0] – 2026-11-19

### Přidáno
- **Sekvenční logika:** klopné obvody RS, D řízený úrovní, D, JK a T řízené hranou (náběžnou i sestupnou), počáteční stav; generátor hodin s nastavitelnou frekvencí.
- Restart simulace (Ctrl+R), hodiny v časovém diagramu, nabídka Shift+A s kategoriemi.
- **Nápověda** (F1) česky i anglicky jako okno i jako editor v oblasti; rozdělování oblastí (vedle sebe, pod sebe).
- Automatické balíčky pro šest platforem na stránce Releases (Windows x64/ARM64, macOS ARM/Intel, Linux x64, Raspberry Pi).
- Příklady: klopný obvod D s hodinami, čítač 0–7, posuvný registr.

### Změněno
- Negace se kreslí indikátorem negace (trojúhelník) podle ČSN EN 60617-12.

## [0.1.0] – 2026-11-18

Bez vydání na GitHubu (jen zdrojový kód).

### Přidáno
- **Kreslení schémat:** součástky na mřížce s otáčením, vodiče tažením, odbočky, výběr obdélníkem, přesun, duplikace, mazání, zpět / znovu.
- **Simulace:** událostní simulátor se zpožděním hradel, hodnotami 0 / 1 / X / Z, krokováním a odhalením kmitání.
- Součástky: přepínač, tlačítko, konstanty, hradla se 2–8 vstupy, LED.
- Panel vlastností, hierarchie, časový diagram a pravdivostní tabulka ze skutečného obvodu.
- Ukládání a otevírání souborů `.logicflow`, vlastní okno pro soubory, dotaz na neuložené změny.
- Příklady: AND / OR, poloviční sčítačka, klopný obvod RS z hradel NOR.

## [0.0.1] – 2026-11-18

Základ projektu, bez vydání.

### Přidáno
- Rozhraní ve stylu Blenderu: tmavý motiv, dělitelné oblasti, pracovní plochy Návrh / Simulace / Analýza / Paměť.
- Simulační jádro s hodnotami 0 / 1 / X / Z a základními hradly, čeština a angličtina.
- CI pro Windows, macOS, Linux a Raspberry Pi.

## Plán dalších verzí

Orientační – pořadí a obsah se mohou změnit. Podrobný plán vede autor projektu.

### 0.5 (2027)
- **Sběrnice 1–64 bitů:** rozdělovač, třístavový budič, vstup s číslem, hex klávesnice, logická sonda, funkční bloky se sběrnicovými vývody.
- **Edice Škola:** nastavení pro učebnu se zamykáním, Správa učebny, školní knihovny (učitelská a výměnná složka třídy).
- **Rozvinutí schématu:** pravé tlačítko na podobvodu nebo bloku → Rozvinout, nebo celé schéma najednou – o jednu úroveň nebo až po hradla a klopné obvody, v pohledu jen pro čtení s orámovanými instancemi; uložení rozvinutého obvodu jako nového projektu.
- **Vestavěné jazyky němčina, francouzština, polština, maďarština a ruština** (malá úprava schválená do 0.5): balíčky jsou součástí programu a vydání. Jde o **strojový překlad** bez revize rodilými mluvčími; opravy jsou vítány a po revizi se označení změní.
- **Podepsané soubory z GitHubu:** informace o nové verzi, kontrolní součty balíčků a knihovny jsou elektronicky podepsané (Ed25519, Minisign) a program podpis ověřuje; ověřené knihovny mají značku „✓ LogicFlow“. Atestace balíčků GitHubu, upozornění na neoficiální sestavení. Klíče spravuje autor samostatným programem **LogicFlow Klíče** se stejným vzhledem jako LogicFlow.

### 1.0 (2027)
Dosavadní plán 0.6, vydá se jako **1.0**: první číslo je od teď nenulové, takže balíček pro Microsoft Store má stejné číslo jako program (1.0.0 → 1.0.0.0). Verze 0.5 do Storu nepůjde (Store nepřijímá verze 0.x).
- Paměti ROM, RAM, EEPROM s hex editorem.
- Panel nástrojů s ikonami ve dvou podobách: kompaktní a velké ikony se záložkami (dotyk, projektor).
- Plošky rozhraní podobvodu (vstupy a výstupy podobvodu s názvem a pořadím, i sběrnicové), LED uvnitř podobvodu jako indikátory na jeho značce (malá tečka u popisku) a návěští sítí – propojení podle názvu bez vodičů, i pro VCC a GND.
- **Maticová zapojení:** maticová klávesnice 4×4 a 3×4, bodová matice LED 5×7 a 8×8 s dosvitem (skenování a multiplexování displejů).
- **Barva segmentů zobrazovačů:** sedmisegmentovku a hex displeje lze nastavit na červenou, zelenou, žlutou, modrou nebo bílou stejně jako LED; pozadí displeje zůstává tmavé.
- **Podpisy učitelů (edice Škola):** učitel si v programu vytvoří klíč a pošle žádost o certifikát; podepsané knihovny a zadání úloh žák pozná podle značky „✓ jméno učitele, škola“ a upozornění na změnu po podpisu. Žádosti vyřizuje autor v programu LogicFlow Klíče.
- **Způsoby distribuce – tři varianty téhož programu:** přenosná (ZIP / tar.gz, program v jednom souboru i s knihovnami), **instalátor pro Windows** (Inno Setup, jen pro uživatele bez práv správce: nabídka Start, přiřazení přípon `.logicflow` a `.lflib`, odinstalace; x64 i ARM64) a **balíček pro Microsoft Store** (MSIX x64 a ARM64, podepisuje Microsoft; vypnutá kontrola aktualizací, aktualizuje Store; podklady a texty pro Partner Center). Všechny tři sestavuje workflow vydání ze stejného `logicflow.exe`. Při práci na 0.5 se hlídá, aby nic nebránilo sestavení balíčku pro Store (zápisy jen do profilu uživatele, žádné spoléhání na složku programu).

### 1.1 (2027)
- Export do VHDL.

### 1.2 (2027)
- Obvody řady 74xx (pouzdro DIP s vývody VCC a GND), příručka v PDF, vzorové úlohy.
- **Obvody CMOS:** u obvodů 74xx volba řady LS (TTL) / HC / HCT s vlivem na simulaci (nepřipojený vstup, zpoždění) a vybrané obvody řady 4000 (CD4xxx).
- Tlačítko a spínač se dvěma vývody, rezistor pull-up, výstupy s otevřeným kolektorem.

### 1.3 (září 2027)
- Verze pro výuku.
- Odkaz Podpořit vývoj v nabídce Nápověda a v okně O aplikaci (dobrovolný příspěvek, bez připomínek v programu).

### Kolem verze 1.3 a později
- **Webová verze** pro iPhone, iPad, Android a Chromebooky (v prohlížeči, instalovatelná na plochu) s dotykovým ovládáním.
- Online knihovna obvodů přímo v programu.
- Verilog, Karnaughovy mapy, nahrání do FPGA, úlohy s automatickou kontrolou.

[Nevydáno]: https://github.com/SJFidrmuc/LogicFlow/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/SJFidrmuc/LogicFlow/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/SJFidrmuc/LogicFlow/releases/tag/v0.3.1
[0.3.0]: https://github.com/SJFidrmuc/LogicFlow/compare/v0.2.0...v0.3.1
[0.2.0]: https://github.com/SJFidrmuc/LogicFlow/releases/tag/v0.2.0
[0.1.0]: https://github.com/SJFidrmuc/LogicFlow/commit/2d78684
[0.0.1]: https://github.com/SJFidrmuc/LogicFlow/commit/78db4ae
