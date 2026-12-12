# Součástky

Součástky jsou v nabídce Shift+A i v Knihovně součástek rozdělené do skupin. Tato kapitola popisuje vstupy, hradla a výstupy. Klopné obvody a funkční bloky mají vlastní kapitoly.

| Součástka | Značka | Funkce |
| --- | --- | --- |
| Přepínač | čtvereček s 0 nebo 1 | vstup 0 nebo 1; v simulaci se přepíná kliknutím, v režimu úprav dvojklikem |
| Tlačítko | – | vstup, dává 1 jen po dobu stisku; v režimu úprav se stiskne druhým stiskem dvojkliku |
| Konstanta 0, Konstanta 1 | – | pevná logická hodnota |
| Napájení VCC | čára s příčkou a nápisem VCC | logická 1 se značkou napájení |
| Zem GND | značka země (tři zkracující se čáry) | logická 0 se značkou země |
| Generátor hodin | obdélníkový průběh | pravidelný hodinový signál 0,1–100 Hz (viz [Sekvenční obvody](sekvencni-obvody.md)) |
| BUF | [1] | opakovač (budič) |
| NOT | [1] s indikátorem negace | invertor |
| AND | [&] | logický součin – 1, když jsou všechny vstupy 1 |
| OR | [≥1] | logický součet – 1, když je aspoň jeden vstup 1 |
| NAND, NOR | [&], [≥1] s indikátorem negace | negovaný součin, negovaný součet |
| XOR | [=1] | nonekvivalence – 1 při lichém počtu jedniček |
| XNOR | [=1] s indikátorem negace | ekvivalence – negovaný XOR |
| LED | kroužek | výstup, svítí při 1; při X nebo Z ukáže písmeno |
| LED (anoda, katoda) | kroužek se značkou diody | svítí při A = 1 a K = 0 (viz níže) |

## Napájení VCC a GND

Značky **VCC** a **GND** dávají stejně jako konstanty pevnou hodnotu 1 a 0, ale vypadají jako napájení ve schématech z elektrotechniky. Každou značku stačí připojit k vývodu, který ji potřebuje; napájecí vodiče se přes celé schéma tahat nemusí. Značky nemají automatický popisek a otáčejí se klávesou R jako ostatní součástky.

Když se síť spojí zároveň s VCC (nebo Konstantou 1) a s GND (nebo Konstantou 0), vznikne **zkrat napájení**. Hodnota sítě je X, vodiče sítě jsou podbarvené červeně a schéma i stavový řádek ukážou hlášku „Zkrat napájení“. Hláška se objeví i tehdy, když je zkrat uvnitř podobvodu.

## Barva LED a LED se dvěma vývody

Ve Vlastnostech nebo v kontextové nabídce (pravé tlačítko → **Barva**) zvolíte barvu LED: červená, zelená, žlutá, modrá nebo bílá. Barva je jen vzhled – simulaci nemění. Hodí se třeba pro semafor nebo pro odlišení výstupů. Zhasnutá LED má tmavý odstín své barvy, takže barva je poznat i tehdy, když nesvítí.

Volba **Vývody** přepíná mezi LED s jedním vývodem (vstup, jako dosud) a **LED se dvěma vývody – anodou A** (vlevo) **a katodou K** (vpravo). Taková LED svítí jen při A = 1 a K = 0, tedy když jí „teče proud“ od anody ke katodě – stejně jako skutečná dioda. Při X nebo Z na kterémkoli vývodu nesvítí. Najdete ji i přímo v nabídce Shift+A → Výstupy → **LED (anoda, katoda)**. Hodí se pro maticová zapojení, kde se LED rozsvítí kombinací řádku a sloupce.

![LED v pěti barvách a LED se dvěma vývody: D1 svítí (A = 1, K = 0), D2 ne (K = 1)](obrazky/led.png)

LED se dvěma vývody **není výstupem obvodu**: nepočítá se do pravdivostní tabulky ani do vývodů podobvodu. Do časového diagramu ji přidat jde – ukazuje, zda svítí. Soubor s LED se dvěma vývody otevře LogicFlow od verze 0.4; barvu starší verze nezobrazí (LED je červená).

Hradla mají 2 až 8 vstupů, počet se nastavuje ve Vlastnostech. Sedmisegmentovka a hex displej jsou popsané v kapitole [Funkční bloky a zobrazovače](funkcni-bloky.md).

## Sběrnice, rozdělovač, slučovač a třístavový budič

**Sběrnice** je vodič, který nese víc bitů najednou (1 až 64). Šířku vodiče nenastavujete – určí ji vývody, ke kterým je vodič připojen; vývod bez sběrnice má šířku 1. Sběrnice se kreslí **silnější čárou** a uprostřed nejdelšího vodiče sítě je její hodnota v šestnáctkové soustavě (při dostatečném přiblížení). Čtveřice bitů s neurčitým bitem se píše **X**, čtveřice samých Z se píše **Z**. Barva čáry odpovídá bitům: samé 0, samé 1, neurčité (X), Z; smíšené 0 a 1 mají barvu jedničky. Ve Vlastnostech vybraného vodiče je hodnota i s šířkou, např. `0xA5 (8 b)`.

Součástky najdete v nabídce Shift+A → **Sběrnice**:

| Součástka | Vývody | Popis |
| --- | --- | --- |
| Rozdělovač sběrnice | 1 vstup, výstupy po skupinách | rozdělí sběrnici na skupiny bitů |
| Slučovač sběrnice | vstupy po skupinách, 1 výstup | složí skupiny bitů do sběrnice |
| Třístavový budič | D, EN → Y | při EN = 1 předá D, při EN = 0 je výstup odpojený (Z) |

U rozdělovače a slučovače se ve Vlastnostech zapisují **skupiny jako seznam šířek od nejnižšího bitu**, např. `4, 4` (osm bitů na dolní a horní půlbajt) nebo `1, 7` (odbočení bitu 0). Skupin je nejvýš 32 a součet šířek nejvýš 64. U třístavového budiče se nastavuje šířka 1 až 64 bitů.

Když se na jedné síti potkají vývody **různé šířky**, je to chyba zapojení: vodiče sítě se podbarví oranžově, síť má hodnotu X a ve Vlastnostech vodiče je hlášení. Když dva budiče na jedné síti vedou na stejném bitu **0 proti 1** (kolize), je tento bit X a vodiče se podbarví červeně. Třístavový budič, který je vypnutý, kolizi nedělá, protože jeho výstup je Z.

Rozhraní podobvodu má zatím šířku 1 bit; sběrnice do podobvodu zabalit nejde bez nesouhlasu šířek. Vstup s číslem, hex klávesnice, sonda a časový diagram se sběrnicí přibudou v dalších částech verze 0.5. Soubor se sběrnicovými součástkami otevře LogicFlow od verze 0.5.

## Vstup s číslem, hex klávesnice, hex displej a sonda pro sběrnice

Čtyři prvky slouží k zadávání a zobrazování celých čísel na sběrnici. Najdete je v nabídce Shift+A: **Vstup s číslem** a **Hex klávesnice** v kategorii Vstupy, **Hex displej (sběrnice)** a **Logická sonda** v kategorii Výstupy.

- **Vstup s číslem** má jeden výstup Y o šířce 1 až 64 bitů a na symbolu ukazuje své číslo v šestnáctkové soustavě. V režimu simulace na něj stačí kliknout (v režimu úprav dvakrát), otevře se okno pro zadání čísla: `0xA5` hexadecimálně, `0b10100101` binárně nebo `165` dekadicky. Číslo i šířku lze nastavit také ve Vlastnostech. Bity nad zvolenou šířkou se zahodí.
- **Hex klávesnice** má šestnáct kláves 0 až F. Klávesa se v simulaci stiskne kliknutím a drží se, dokud tlačítko myši držíte. Výstup **Y** (4 bity) nese kód poslední stisknuté klávesy a zůstává na něm i po uvolnění; výstup **K** je 1 jen tehdy, když je některá klávesa stisknutá.
- **Hex displej (sběrnice)** má jeden vstup D o šířce 1 až 32 bitů (šířka a strana vývodu se nastavují ve Vlastnostech) a ukazuje tolik hexadecimálních číslic, kolik je čtveřic bitů. Neurčitá čtveřice se zobrazí jako **X**, čtveřice samých Z jako **Z**. Původní hex displej se čtyřmi vývody zůstává.
- **Logická sonda** má jeden vstup o šířce 1 až 64 bitů a ukazuje hodnotu v hex i binárně (binárně do 16 bitů). Barva odpovídá bitům jako u sběrnice.

Šířka vstupu displeje nebo sondy musí souhlasit se sběrnicí, ke které je připojena; jinak jde o chybu šířek (viz výše). Tyto prvky nejsou součástí rozhraní podobvodu ani pravdivostní tabulky. Soubor s nimi otevře LogicFlow od verze 0.5.

## Značky podle normy

Značky hradel odpovídají normě ČSN EN 60617-12 (obdélníkové značky se symbolem &, ≥1, =1, 1). Negace se značí **indikátorem negace**, malým pravoúhlým trojúhelníkem na vývodu.

## Americké značky

V nabídce **Zobrazit → Značky** jde přepnout na americké tvarové značky podle ANSI/IEEE Std 91: AND jako „D“, OR jako štít, negace kroužkem. Volba platí jen pro váš počítač a do souboru obvodu se neukládá. Obvod otevřený jinde se zobrazí podle tamního nastavení.

![Stejná hradla v evropském a americkém stylu](obrazky/znacky.png)

> **Připravuje se:** paměti ROM, RAM a EEPROM a obvody řady 74xx. V Knihovně součástek jsou už vidět jako připravované položky.
