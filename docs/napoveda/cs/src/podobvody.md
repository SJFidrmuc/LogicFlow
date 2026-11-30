# Podobvody

Podobvod je samostatný obvod, který vložíte do jiného jako jednu součástku. Například poloviční sčítačku použijete dvakrát v úplné sčítačce. Vstupy podobvodu jsou jeho přepínače a tlačítka, výstupy jeho LED (s jedním vývodem). Pořadí vývodů na značce určují jejich popisky (A, B, C…).

## Postup

1. V oblasti **Hierarchie** klikněte na **+ Nový podobvod**. Otevře se prázdný list a v záhlaví schématu uvidíte cestu *Hlavní obvod / Podobvod 1*.
2. Nakreslete obvod se vstupy (přepínači) a výstupy (LED) a vyzkoušejte ho, třeba i s pravdivostní tabulkou.
3. V Hierarchii ho pojmenujte v poli **Název**.
4. Klávesou **Tab** se vrátíte do hlavního obvodu. Podobvod pak vložíte z **Shift+A → Podobvody** nebo z Knihovny součástek.

![Úplná sčítačka ze dvou podobvodů a Hierarchie s listy projektu](obrazky/podobvody.png)

## Práce s podobvody

- **Tab** nad vybranou značkou podobvodu ho otevře, další Tab vrátí zpět (jako skupiny uzlů v Blenderu). Mezi listy jde přecházet i kliknutím v Hierarchii.
- Úpravy podobvodu se projeví ve všech jeho instancích. Když přidáte vstup nebo výstup, značka dostane další vývod.
- Podobvod může obsahovat další podobvody, ale ne sám sebe.
- Použitý podobvod nejde smazat. Nejdřív odstraňte jeho instance.
- Hodiny je potřeba přivést zvenku přes vstup podobvodu. Generátor hodin uvnitř podobvodu stojí.
- Simulace zachovává zpoždění hradel i uvnitř podobvodů a každá instance má vlastní stav (např. vlastní klopné obvody).
- Celý projekt včetně všech podobvodů se ukládá do jednoho souboru.

## Podobvod z výběru

Část schématu, kterou už máte nakreslenou, zabalíte do podobvodu přímo na místě:

1. Vyberte hradla a bloky, které mají být uvnitř (tažením myší nebo klikáním se Shiftem). Přepínače a LED klidně vyberte také.
2. **Ctrl+G** (nebo pravé tlačítko → **Vytvořit podobvod z výběru**, případně nabídka Úpravy).

- Vybrané součástky se přesunou do nového podobvodu „Podobvod 1“ (přejmenujete ho v Hierarchii) a na jejich místo se postaví jeho značka.
- **Vstupy a výstupy vzniknou samy** z vodičů, které z výběru vedou ven: co se do výběru přivádí, je vstup, co z něj vychází, je výstup. Značka se k těmto vodičům hned připojí, takže obvod počítá stejně jako předtím.
- **Přepínače, tlačítka, hodiny, LED a zobrazovače zůstanou venku**, i když jsou ve výběru – obvod dál ovládáte a čtete stejně. Vývody podobvodu dostanou jejich popisky (A, B, Y1…), ostatní se pojmenují A, B, C… a Y1, Y2…
- Uvnitř podobvodu jsou přepínače a LED rozhraní na místech, kde vodiče vedly ven – zapojení vypadá jako předtím.
- Když některý vývod nejde připojit bez dotyku s jiným vodičem, program ho nechá volný a upozorní na to. Připojte ho pak ručně.
- **Ctrl+Z** vrátí schéma do stavu před zabalením.

![Hradla AND a OR zabalená do podobvodu – přepínače a LED zůstaly venku](obrazky/podobvod-z-vyberu.png)

## Hotový obvod jako podobvod

Obvod, který už máte uložený v souboru `.logicflow` (třeba vyzkoušenou poloviční sčítačku nebo úlohu z online knihovny obvodů), vložíte do projektu jako podobvod:

1. **Soubor → Importovat jako podobvod…** (**Ctrl+I**) a vyberte soubor. Náhled ukáže název, autora a licenci obvodu.
2. Značka podobvodu se objeví u ukazatele myši – kliknutím ji položíte (Esc vkládání zruší, podobvod v projektu zůstane).

- Podobvod dostane **název obvodu** z jeho vlastností (Soubor → Vlastnosti obvodu), jinak název souboru. Když už projekt podobvod se stejným názvem má, přidá se číslo, např. „Sčítačka (2)“.
- Vstupy jsou přepínače a tlačítka importovaného obvodu, výstupy jeho LED – stejně jako u každého podobvodu.
- Importuje se **kopie**: pozdější úpravy souboru se do projektu nepromítnou a úpravy podobvodu soubor nezmění.
- Podobvody, které importovaný obvod používá, se přidají s ním. Stejné podobvody, které už projekt má, se použijí znovu.
- V režimu simulace import nejde – nejdřív simulaci zastavte (Esc).

## Knihovny prvků

Hotová zapojení najdete v oblasti **Knihovna součástek** pod nadpisem **Knihovny prvků**. Prvky jsou rozdělené podle kategorií (Kombinační obvody, Aritmetika, Sekvenční obvody…) a hledání je najde podle názvu i kategorie.

- **Vestavěná knihovna „Číslicová technika – výukové prvky“** obsahuje 36 zapojení běžných úloh: hradla z NAND a NOR, multiplexory, dekodér, komparátory, převodníky Grayova kódu, sčítačky a odčítačky, klopné obvody, čítače, registry, alarm a semafor.
- **Vestavěná knihovna „Funkční bloky – vnitřní zapojení“** obsahuje zapojení všech funkčních bloků z hradel (viz další část).
- Prvek vložíte stejně jako součástku: klikněte na něj a pak do schématu. Objeví se u ukazatele myši a kliknutím ho položíte.
- Vložený prvek je **podobvod projektu** (kopie). Tabem ho otevřete, upravíte a uloží se s projektem. Prvky, které používá (např. úplné sčítačky ve 4bitové sčítačce), se vloží s ním.
- Vložený podobvod si **pamatuje, odkud pochází** – název knihovny, druh zdroje (vestavěná, osobní, sdílená složka) a verzi prvku. Uvidíte to v **Hierarchii** pod názvem otevřeného podobvodu a v bublině po najetí myší na podobvod v Hierarchii nebo v Knihovně součástek. Záznam se uloží s projektem a přenese se i při kopírování do jiného projektu; projekt jde otevřít i bez knihovny.
- Pod vybraným prvkem uvidíte jeho popis, vývody, autora a licenci.
- **Osobní knihovny** jsou soubory `.lflib` ve složce `Dokumenty/LogicFlow/Knihovny`. Tlačítko **Otevřít složku** ji vytvoří a otevře, po zkopírování souborů klikněte na **Načíst znovu**. Jinou složku zvolíte v **Úpravy → Nastavení…** (tlačítko **Složky knihoven…**).
- **Sdílené složky** (síť, OneDrive, kroužek) přidáte v **Úpravy → Nastavení… → Knihovny**; jejich knihovny se ukážou s označením **Sdílená složka**.

### Export podobvodu do knihovny

Vlastní podobvod uložíte do knihovny, aby šel vložit i do dalších projektů nebo ho mohli používat ostatní ve sdílené složce.

![Okno exportu podobvodu do knihovny](obrazky/export-do-knihovny.png)

- Otevřete podobvod a v Hierarchii klikněte na **Exportovat do knihovny…**. Stejná položka je v nabídce pravého tlačítka na podobvodu v Hierarchii a na jeho značce ve schématu.
- **Knihovna:** nabízí se osobní knihovny a sdílené složky, které nejsou jen pro čtení. Volba **Nová osobní knihovna…** založí nový soubor `.lflib` ve složce osobních knihoven.
- Vyplňte **název prvku**, **kategorii** (z nabídky nebo vlastní), **popis** a nepovinně **anglický název a popis**. **Autor** a **licence** se předvyplní z Nastavení (výchozí licence je CC BY 4.0).
- Podobvody, které exportovaný podobvod používá, se zapíšou s ním jako další prvky. Ty, které v knihovně už jsou beze změny, se znovu nezapisují.
- Pokud podobvod z vybrané knihovny pochází (třeba jste ho z ní vložili a upravili), okno nabídne **Uložit jako**: **novou verzi prvku** (stejný prvek, verze o jedna vyšší – upravené použité podobvody také dostanou novou verzi), nebo **nový prvek** (původní zůstane beze změny).
- Po exportu má podobvod v projektu záznam původu z této knihovny; projekt pak uložte.

### Úprava knihovny jako dokumentu

Knihovnu prvků můžete otevřít a upravovat jako samostatný dokument.

![Knihovna otevřená jako dokument](obrazky/knihovna-dokument.png)

- **Soubor → Nová knihovna** založí knihovnu s jedním prázdným prvkem. **Soubor → Otevřít knihovnu…** otevře soubor `.lflib` (okno začíná ve složce osobních knihoven). U osobní knihovny a u sdílené složky, která není jen pro čtení, je v Knihovně součástek tlačítko **Upravit knihovnu**.
- V Hierarchii jsou místo listů projektu **Prvky knihovny**. Prvky upravujete stejně jako podobvody: kreslení, Tab, simulace, pravdivostní tabulka. **+ Nový prvek** přidá prázdný prvek, název změníte v poli **Název**.
- **Vlastnosti prvku…** (pod otevřeným prvkem nebo pravým tlačítkem v Hierarchii): kategorie, popis, anglický název a popis, autor a licence; vidíte i verzi a identitu prvku. **Vlastnosti knihovny…** (Soubor nebo klik na název knihovny nahoře v Hierarchii): název, popis, překlad, autor a licence knihovny.
- **Zkušební plocha** slouží k vyzkoušení prvků – vložte na ni prvek a simulujte. Do knihovny se neukládá.
- **Ctrl+S** uloží soubor `.lflib`. Každý změněný prvek dostane verzi o jedna vyšší, nezměněné prvky si verzi nechají. Uložená knihovna se hned ukáže v Knihovně součástek.

> **Připravuje se:** školní knihovny (edice Škola).

> **Hotový příklad:** Soubor → Příklady → Úplná sčítačka ze dvou podobvodů.

## Vnitřní zapojení funkčních bloků

Každý funkční blok (multiplexor, dekodér, kodér, sčítačka, komparátor, převodník BCD na 7 segmentů, čítač, registr, posuvný registr) jde rozkliknout až na hradla.

- Vyberte blok ve schématu a stiskněte **Tab** (nebo pravé tlačítko → **Otevřít vnitřní zapojení**). Otevře se jeho zapojení z hradel se stejně pojmenovanými vývody.
- Zapojení je **jen pro čtení**: vlevo nahoře je štítek s názvem bloku, vstupy jde přepínat a simulovat, ale schéma nejde měnit. Projekt zůstane beze změny.
- Sekvenční bloky jsou z klopných obvodů T a D. **Tab** na klopném obvodu jde hlouběji – klopný obvod D je ze šesti hradel NAND (zapojení obvodu 7474).
- **Tab** v prázdném místě vrátí o úroveň výš, z nejvyšší úrovně zpět do projektu. Rovnou do projektu vede tlačítko **Zpět do projektu** v Hierarchii nebo odkaz **Hlavní obvod** v záhlaví schématu.
- Tlačítko **Vložit do projektu jako podobvod** v Hierarchii zkopíruje zapojení do projektu jako upravitelný podobvod (vloží se u ukazatele myši jako prvek z knihovny).
- Zapojení z hradel se od bloku liší ve dvou věcech: nepřipojené vstupy **EN** a **R** mají hodnotu X (blok bere EN jako 1 a R jako 0) a sekvenční zapojení je po spuštění v neznámém stavu X, dokud ho **R = 1** nevynuluje (blok začíná ve stavu 0).
- Všechna zapojení najdete i v panelu knihoven v knihovně **Funkční bloky – vnitřní zapojení**.
