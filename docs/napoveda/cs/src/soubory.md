# Soubory, příklady a nastavení

## Ukládání a otevírání

- **Ctrl+S** uloží obvod, **Ctrl+Shift+S** uloží pod jiným názvem, **Ctrl+O** otevře, **Ctrl+N** vytvoří nový.
- Obvody se ukládají do souborů **.logicflow** i se všemi podobvody. Je to čitelný text (JSON), takže se dá odevzdat, poslat e-mailem nebo uložit do Gitu. Stejný soubor otevřete ve Windows, na Macu, v Linuxu i na Raspberry Pi.
- Okno pro výběr souboru má tlačítka pro domovskou složku a Dokumenty, do řádku s cestou jde napsat libovolnou složku. Tlačítko **+ Nová složka** založí podsložku (třeba pro třídu nebo úlohu) a rovnou do ní přejde.
- Před zavřením programu nebo otevřením jiného obvodu se program zeptá na neuložené změny.
- Soubor jde otevřít i z příkazové řádky: `logicflow obvod.logicflow`
- **Soubor → Importovat jako podobvod…** (**Ctrl+I**) vloží uložený obvod do otevřeného projektu jako podobvod (viz [Podobvody](podobvody.md)).

## Kterou verzí programu soubor otevřete

Soubor `.logicflow` otevře každá verze LogicFlow, která zná **všechny součástky** v něm použité. Novější verze otevře soubor z libovolné starší verze.

| Obvod obsahuje | Otevře LogicFlow |
| --- | --- |
| hradla, přepínače, tlačítka, konstanty, LED | od 0.1 |
| klopné obvody, generátor hodin | od 0.2 |
| funkční bloky, sedmisegmentovku, hex displej, podobvody | od 0.3 |
| napájení VCC a zem GND, LED se dvěma vývody | od 0.4 |
| vlastnosti obvodu (autor, licence…) | otevře i starší verze, ale před 0.4 je při uložení zahodí |
| barvu LED | otevře i starší verze, LED ale ukážou červeně |

Starší verze soubor s neznámou součástkou **odmítne otevřít** s chybovou hláškou – nic se nepoškodí. Pokud obvod odevzdáváte nebo posíláte někomu se starší verzí, použijte jen součástky, které jeho verze zná. Knihovny prvků (`.lflib`) umí program od verze 0.4.

Přesný popis obou formátů – pro autory skriptů a dalších programů – je v repozitáři projektu ve složce [docs/formaty](https://github.com/SJFidrmuc/LogicFlow/tree/main/docs/formaty).

## Vlastnosti obvodu – autor a licence

Okno **Soubor → Vlastnosti obvodu…** (nebo kliknutí na informace nahoře v panelu Hierarchie) ukládá do souboru obvodu informace o něm:

![Okno Vlastnosti obvodu s tlačítkem Přidat se jako spoluautor](obrazky/vlastnosti-obvodu.png)

- **Název**, **autoři**, **popis** (co obvod dělá, k čemu slouží), **licence** a nepovinně **škola / třída**.
- **Nový obvod** (Ctrl+N) dostane autora a licenci z nastavení (viz níže) a dnešní datum vytvoření. Při každém uložení se zapíše datum poslední úpravy.
- U obvodu někoho jiného tlačítko **Přidat se jako spoluautor** připíše vaše jméno na konec seznamu – původní autor zůstává první.
- Změny se projeví tlačítkem **OK**, **Zrušit** je zahodí. Obvod je pak potřeba uložit.
- Název, autoři a licence jsou vidět nahoře v panelu **Hierarchie** (popis po najetí myší) a v okně pro otevření souboru po vybrání souboru – ještě než ho otevřete.
- Do **online knihovny obvodů** se přijímají obvody s vyplněným názvem, autorem, popisem a licencí **CC BY 4.0**.

> **Tip:** Verze 0.3 informace o obvodu nezná – když v ní soubor uložíte, informace se ztratí.

## Export obrázku schématu

**Soubor → Exportovat obrázek…** (**Ctrl+E**) uloží schéma jako obrázek do pracovního listu, prezentace nebo protokolu. Obrázek výběru exportujete i pravým tlačítkem na vybraných součástkách → **Exportovat obrázek výběru…**.

![Okno exportu obrázku s náhledem](obrazky/export-obrazku.png)

- **Rozsah:** celé schéma právě otevřeného listu, nebo jen vybrané součástky a vodiče.
- **Formát:** **PNG** je obyčejný obrázek; **SVG** je vektor – zůstane ostrý při jakémkoli zvětšení, Word, PowerPoint i LibreOffice ho vloží přímo a jde upravit v Inkscapu.
- **Rozlišení** (jen PNG): obrazovka (96 DPI), 150 DPI, nebo 300 DPI pro tisk. Pod náhledem je výsledná velikost v pixelech.
- **Vzhled:** **světlý** na bílém pozadí (pro dokumenty, i když v programu máte tmavý motiv), nebo **podle motivu** programu.
- **Barvy:** **podle simulace** – vodiče a LED v barvách 0 a 1, jak je právě vidíte (úlohy typu „co ukáže LED“); nebo **odstíny šedi** pro černobílý tisk – logická 1 zůstane tmavší než 0.
- **Mřížka** a **průhledné pozadí** podle potřeby.
- **Uložit…** otevře okno pro soubory s příponou `.png` nebo `.svg`; **Kopírovat do schránky** vloží obrázek PNG rovnou do Wordu nebo PowerPointu (Ctrl+V).
- Výběr, zvýraznění pod myší ani mřížka (pokud ji nezapnete) se do obrázku nekreslí. Volby si program pamatuje do zavření.

## Příklady

V nabídce **Soubor → Příklady** je 9 hotových obvodů. Příklad se otevře jako nový obvod, takže ho můžete libovolně upravit a uložit pod vlastním názvem.

![Nabídka Soubor → Příklady](obrazky/priklady.png)

| Příklad | Co ukazuje |
| --- | --- |
| Hradla AND a OR | základní hradla a pravdivostní tabulku |
| Poloviční sčítačka | kombinační obvod z hradel XOR a AND |
| Klopný obvod RS z hradel NOR | paměť složenou z hradel a počáteční stav X |
| Klopný obvod D s hodinami | uložení hodnoty při hraně hodin |
| Čítač 0–7 z klopných obvodů T | asynchronní čítač a časový diagram |
| Posuvný registr 4 bity | posun dat řetězcem klopných obvodů D |
| Multiplexor 4:1 | funkční blok MUX |
| Dekadický čítač se sedmisegmentovkou | čítač, převodník BCD/7SEG a nulování při stavu 10 |
| Úplná sčítačka ze dvou podobvodů | podobvody a jejich vnoření |

## Jazyk, značky a motiv

- **Jazyk** přepnete tlačítky CS / EN vpravo nahoře, v nabídce **Zobrazit → Jazyk** nebo v okně **Nastavení**. Změna platí hned, bez restartu. Nabídka ukazuje i jazyky z jazykových balíčků (viz níže).
- **Styl značek** (evropské podle ČSN EN 60617-12, nebo americké ANSI/IEEE) zvolíte v **Zobrazit → Značky**.
- **Motiv** – tmavý (výchozí), světlý, nebo podle nastavení systému – zvolíte v **Zobrazit → Motiv**. Světlý motiv se hodí pro projektor ve světlé třídě a pro snímky do pracovních listů: plátno je světlé, obrysy tmavé a logická 1 je sytě tmavě zelená, takže se od 0 liší i jasem. Volba **Podle systému** se řídí tmavým nebo světlým režimem operačního systému a přepne se sama, když ho změníte.

![Obvod ve světlém motivu](obrazky/motiv-svetly.png)
- Při prvním spuštění se obojí nastaví podle systému: čeština v českém a slovenském prostředí, jinak angličtina; americké značky v americkém prostředí. Vaši ruční volbu si program pamatuje v souboru s nastavením.

## Nastavení

Okno **Úpravy → Nastavení…** sdružuje osobní nastavení. Program si ho pamatuje v souboru s nastavením.

- **Obecné:** jazyk, styl značek, motiv a povolení úprav za běhu simulace (stejné volby jako v nabídkách) a zobrazování úvodní obrazovky při spuštění.
- **Autor a licence:** vaše jméno a výchozí licence (CC BY 4.0). Použijí se u prvků exportovaných do knihovny a v informacích o obvodu.
- **Knihovny:** složka osobních knihoven (výchozí `Dokumenty/LogicFlow/Knihovny`) a **sdílené složky** – složky na síti, na OneDrivu nebo kroužku, jejichž knihovny uvidíte v Knihovně součástek. U sdílené složky volba **jen pro čtení** znamená, že do ní program nic nezapíše. Nedostupná složka (odpojená síť) se v knihovně ukáže jako upozornění.
- **Soubor s nastavením** je čitelný text `logicflow.toml`: ve Windows `%APPDATA%\LogicFlow` (s cestovním profilem se přenáší na další počítače), v macOS `~/Library/Application Support/LogicFlow`, v Linuxu a na Raspberry Pi `~/.config/logicflow`. Tlačítko **Otevřít složku s nastavením** ho ukáže ve správci souborů.
- **Jazykové balíčky:** kromě češtiny a angličtiny má program vestavěnou **němčinu, francouzštinu, polštinu, maďarštinu a ruštinu** (strojový překlad, opravy vítány) a jazyk systému použije, je-li mezi nimi. Další jazyky přidáte do složky `lang` vedle `logicflow.toml`. Soubor `uk.ftl` v ní přidá ukrajinštinu (název souboru je kód jazyka, např. `uk`, `sk`, `ja`); soubor s kódem vestavěného jazyka (např. `de.ftl`) vestavěný překlad nahradí; texty, které v balíčku chybí, se berou z češtiny. Nalezený jazyk se objeví v nabídce **Zobrazit → Jazyk** i v **Nastavení**, kde je také **Otevřít složku jazyků**, **Načíst jazyky znovu** (po přidání nebo úpravě souboru) a **Uložit šablonu překladu** – soubor `sablona-prekladu.txt` se všemi texty, který přejmenujete na `<kód jazyka>.ftl` a přeložíte. Název jazyka a autora překladu vezme program z hlavičky souboru (`language-name`, `language-author`); chyby v souborech se vypíšou v Nastavení. Nápověda a názvy příkazů zůstávají česky.
- Soubor jde upravit i ručně. Když ho program nedokáže přečíst, odloží ho jako `logicflow.toml.bak` a použije výchozí nastavení.
- **Obnovit výchozí nastavení…** (s potvrzením) vrátí jazyk a značky podle systému a smaže jméno autora, licenci i složky knihoven.

## Nabídka Nápověda

- **Nápověda** (F1) otevře tuto nápovědu v programu.
- **Webová stránka projektu** otevře www.logicflow-sim.cz.
- **Zkontrolovat aktualizace…** hned zjistí, zda je k dispozici novější verze (viz níže).
- **O aplikaci** ukazuje verzi programu, licenci a odkazy na web a zdrojový kód. Verzi uvádějte při hlášení chyby.

## Kontrola aktualizací

Program jednou denně při spuštění zjistí, zda je k dispozici novější verze. Když ano, ukáže se po úvodní obrazovce pod horní lištou nenápadný pruh – žádné vyskakovací okno:

![Pruh s oznámením o nové verzi](obrazky/nova-verze.png)

- **Co je nového** ukáže hlavní novinky verze.
- **Stáhnout** otevře v prohlížeči balíček pro váš systém (nebo stránku vydání). Program se sám nepřepisuje – nový balíček rozbalte jako při první instalaci.
- **Připomenout později** pruh skryje; znovu se ukáže při spuštění v některý další den.
- **Přeskočit tuto verzi** – tuto verzi už program nenabídne, až další novější.
- Kontrolu vypnete v **Úpravy → Nastavení…** (Kontrolovat aktualizace); tam je i datum poslední kontroly. Ručně ji spustíte v **Nápověda → Zkontrolovat aktualizace…**.
- Ve verzi z **Microsoft Storu** se kontrola nespouští a tato položka ani volba v Nastavení se nezobrazí: program aktualizuje obchod.
- **Soukromí:** program jen stáhne malý soubor `latest.json` z vydání na GitHubu (stejně jako prohlížeč stahuje soubor). Nic se neodesílá – žádné údaje o vás, počítači ani používání programu. Bez připojení k internetu se nic nestane.
- Ve škole funguje i přes proxy: program použije proxy z nastavení Windows nebo z proměnných prostředí a certifikáty ze systému.
