# Texty pro web www.logicflow-sim.cz

Připravené texty pro repozitář `SJFidrmuc/LogicFlow-web` (Markdown pro Zolu). Zveřejnit **až po schválení v certifikaci Store**; do `[ODKAZ NA STORE]` pak vložit adresu produktu z Partner Center (tvar `https://apps.microsoft.com/detail/…`). Stránka **Soukromí** (oddíl 2) musí být na webu ještě před podáním, protože její adresa se zadává do Partner Center.

Web nemá samostatnou sekci aktualit: novinky vydaných verzí se na stránku Vývoj doplňují samy z přehledu změn. Oddíl 1 je text pro aktualitu (úvod, sdílení, Google Sites varianta); chcete-li na GitHub verzi webu sekci Aktuality, dá se doplnit jako stránka s krátkými příspěvky.

---

## 1. Aktualita

### Česky

**LogicFlow 0.4 je i v Microsoft Storu**

LogicFlow, simulátor logických obvodů pro výuku číslicové techniky, si teď můžete nainstalovat přímo z Microsoft Storu: [ODKAZ NA STORE].

Proč Store? Instalace je jedním kliknutím, balíček podepisuje Microsoft, takže Windows nehlásí nerozpoznanou aplikaci (SmartScreen), a nové verze se doinstalují samy. Hodí se hlavně žákům a studentům doma. Je pro Windows 10 a 11, na běžných počítačích i na procesorech ARM.

Co je jinak: číslo verze v obchodě je 1.4.0.0, v programu zůstává 0.4.0 (Store nepřipouští verzi začínající nulou). Program je stejný jako ve verzi ke stažení, zdarma, bez reklam a bez registrace. Ke stažení ve formě ZIPu zůstává i nadále na stránce [Stáhnout](@/stahnout.md), pro macOS, Linux a Raspberry Pi je jen tam.

Co nového přinesla verze 0.4, najdete na stránce [Vývoj](@/vyvoj.md).

Krátká verze pro sdílení: *LogicFlow, simulátor logických obvodů pro výuku, je teď i v Microsoft Storu – zdarma, jedním kliknutím, bez varování SmartScreen. [ODKAZ NA STORE] #LogicFlow #číslicovátechnika*

### English

**LogicFlow 0.4 is now in the Microsoft Store**

LogicFlow, a logic circuit simulator for teaching digital electronics, can now be installed straight from the Microsoft Store: [LINK TO STORE].

Why the Store? Installation takes one click, Microsoft signs the package so Windows does not show the SmartScreen warning about an unrecognised app, and new versions install by themselves. It suits pupils and students at home in particular. It runs on Windows 10 and 11, on ordinary PCs and on ARM processors.

What is different: the version number in the Store is 1.4.0.0, while the program itself says 0.4.0 (the Store does not allow a version starting with zero). The program is the same as the downloadable one: free, no ads, no registration. The ZIP download stays on the [Download](@/stahnout.md) page, which is also the only place for macOS, Linux and Raspberry Pi.

What version 0.4 brought is on the [Development](@/vyvoj.md) page.

Short version for sharing: *LogicFlow, a logic circuit simulator for teaching, is now in the Microsoft Store – free, one click, no SmartScreen warning. [LINK TO STORE] #LogicFlow #digitalelectronics*

---

## 2. Stránka Soukromí – doplnit o program

Stránka `content/soukromi.md` dnes popisuje jen web. Zásady pro Store musí popisovat i program. Doplnit tento oddíl (nad „Údaje z formulářů“) a upravit hlavičku: `title = "Soukromí a cookies"` ponechat, `description = "Jak web a program LogicFlow zachází s cookies, s údaji z formulářů a se sítí."`, `podnadpis = "Web nepoužívá cookies ani analytiku, program neodesílá žádné údaje o vás"`.

### Česky (`content/soukromi.md`)

```markdown
## Program LogicFlow

Program LogicFlow (aplikace pro Windows, macOS a Linux, včetně verze z Microsoft Storu) **neshromažďuje žádné osobní údaje**. Nemá uživatelské účty, reklamu ani analytiku a neodesílá žádné údaje o tom, jak ho používáte.

- **Vaše soubory:** obvody (`.logicflow`) a knihovny (`.lflib`) se ukládají jen tam, kam je uložíte vy. Program je nikam neposílá.
- **Nastavení:** ukládá se do souboru `logicflow.toml` ve složce nastavení vašeho uživatelského profilu a nikam se neodesílá.
- **Kontrola aktualizací:** jednou denně při spuštění program stáhne z GitHubu malý veřejný soubor `latest.json` s číslem nejnovější verze. Při stažení GitHub, stejně jako každý server, technicky zpracuje vaši IP adresu a údaj o programu (`LogicFlow/číslo verze`). Autor programu tyto údaje nezíská a program o vás ani o vašich souborech nic nesděluje. Kontrolu lze vypnout v Nastavení; ve verzi z Microsoft Storu se nespouští vůbec, aktualizuje obchod.
- **Odkazy v nápovědě:** otevírají se ve vašem prohlížeči; platí pak zásady daného webu.
- **Microsoft Store:** při instalaci z obchodu zpracovává údaje Microsoft podle [svých zásad ochrany soukromí](https://privacy.microsoft.com/privacystatement). Autor v Partner Center vidí jen souhrnné statistiky (počty instalací, hlášení o pádech) bez možnosti poznat konkrétního uživatele.

Dotazy k soukromí napište přes [kontaktní formulář](@/o-projektu/_index.md) nebo na [GitHub](https://github.com/SJFidrmuc/LogicFlow/issues). Do veřejných hlášení na GitHubu prosím nevkládejte osobní údaje ani obsah svých souborů.
```

### English (`content/soukromi.en.md`)

```markdown
## The LogicFlow program

The LogicFlow program (an application for Windows, macOS and Linux, including the Microsoft Store version) **does not collect any personal data**. It has no user accounts, no advertising and no analytics, and it does not send any data about how you use it.

- **Your files:** circuits (`.logicflow`) and libraries (`.lflib`) are saved only where you save them. The program does not send them anywhere.
- **Settings:** they are stored in the file `logicflow.toml` in the settings folder of your user profile and are not sent anywhere.
- **Update check:** once a day at start-up the program downloads a small public file `latest.json` from GitHub with the number of the latest version. As with any server, GitHub technically processes your IP address and the program identifier (`LogicFlow/version number`) when it is downloaded. The author of the program does not receive these data, and the program tells nobody anything about you or your files. The check can be switched off in Settings; in the Microsoft Store version it does not run at all, as the Store updates the program.
- **Links in the help:** they open in your browser; the policy of that website then applies.
- **Microsoft Store:** when you install from the Store, Microsoft processes data under [its privacy statement](https://privacy.microsoft.com/privacystatement). In Partner Center the author sees only aggregate statistics (numbers of installs, crash reports) with no way to identify an individual user.

Send questions about privacy through the [contact form](@/o-projektu/_index.md) or on [GitHub](https://github.com/SJFidrmuc/LogicFlow/issues). Please do not put personal data or the contents of your files into public reports on GitHub.
```

---

## 3. Stránka Stáhnout – doplnit Microsoft Store

Po schválení ve Storu v `content/stahnout.md` přidat kartu k ostatním (za kartu Windows) a upravit upozornění SmartScreen. V `stahnout.en.md` obdobně. Tlačítko s adresou ze Storu je oficiální odznak „Získat z Microsoft Store“ – jeho grafiku a pokyny dává Microsoft (https://developer.microsoft.com/store/badges); do té doby stačí textový odkaz.

### Česky

```markdown
{% karta(nadpis="Windows – Microsoft Store") %}
Nainstalujte LogicFlow z [Microsoft Storu]([ODKAZ NA STORE]): jedním kliknutím, bez varování SmartScreen a s automatickými aktualizacemi. Číslo verze v obchodě je o jedničku vyšší hlavní číslo (1.4.0.0 = program 0.4.0).
{% end %}
```

V rámečku „Windows hlásí nebezpečnou aplikaci?“ nahradit větu „Podepsaná verze je v plánu.“ za:

```markdown
Verzi z [Microsoft Storu]([ODKAZ NA STORE]) podepisuje Microsoft a toto varování nezobrazí. Podepsání verze ke stažení (SignPath Foundation) je v plánu.
```

### English

```markdown
{% karta(nadpis="Windows – Microsoft Store") %}
Install LogicFlow from the [Microsoft Store]([LINK TO STORE]): one click, no SmartScreen warning and automatic updates. The version number in the Store has a major number one higher (1.4.0.0 = program 0.4.0).
{% end %}
```

and in the “Windows reports a dangerous app?” box replace “A signed version is planned.” with:

```markdown
The version from the [Microsoft Store]([LINK TO STORE]) is signed by Microsoft and does not show this warning. Signing the downloadable version (SignPath Foundation) is planned.
```
