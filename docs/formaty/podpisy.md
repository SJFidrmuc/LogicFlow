# Podpisy a certifikáty

**Česky** · [English](podpisy.en.md)

Od verze **0.5.0** (nevydáno). Popis formátů, které čte a zapisuje knihovna `logicflow-podpis`: **certifikát** `.lfcert`, **seznam odvolaných klíčů** `odvolane.json` a **otisk klíče**. Návrh a důvody: `claude/podepisovani-navrh.md` v plánu projektu; postup vytvoření kořenových klíčů: [LogicFlow-klice](https://github.com/SJFidrmuc/LogicFlow-klice/blob/main/docs/postup-korenove-klice.md).

## Podpis a klíče

- Podpis je **Ed25519 (eliptická křivka Curve25519) ve formátu Minisign** s **předem hašovaným obsahem** (výchozí tvar Minisign, `minisign -S`). Starší tvar bez předhašování (`-l`) program **odmítne**. Kdokoli může podpis ověřit i bez LogicFlow příkazem `minisign -V`.
- **Veřejný klíč** je řádek `RWQ…` (Base64 z 2 bajtů `Ed`, 8 bajtů ID klíče a 32 bajtů klíče), buď samotný, nebo jako soubor `.pub` s řádkem `untrusted comment:`.
- **ID klíče** je těchto 8 bajtů jako 16 velkých šestnáctkových číslic (`E33AC04A69819E93`). Slouží k nalezení klíče; samo nic nedokazuje.
- **Otisk klíče** slouží k porovnání očima: `LF-XXXX-XXXX-XXXX-XXXX-XXXX`. Je to prvních 100 bitů z SHA-256 nad bajty `LogicFlow otisk klice v1` + `0x00` + 32 bajtů klíče, zapsaných abecedou `ABCDEFGHJKLMNPQRSTUVWXYZ23456789` (bez snadno zaměnitelných znaků) po 5 bitech. Je dost dlouhý, aby se k němu nedal vyrobit jiný klíč se stejným otiskem. Příklad: klíč `RWTjOsBKaYGek+Lwl2RgEt6ropqKU/ZqD7nw+7y+7ICBRb/czDI1TL84` má ID `E33AC04A69819E93` a otisk `LF-DHDR-S8RT-HXP6-YPGE-UGRV`.

## Co se podepisuje: kanonický JSON

Certifikát i seznam odvolaných klíčů jsou dokumenty JSON, které nesou svůj podpis v poli **`podpis`** (text podpisu Minisign včetně řádků komentářů). Podepisuje se **kanonický zápis dokumentu bez pole `podpis`** (nejvyšší úroveň):

- klíče objektů seřazené podle bajtů (UTF-8), žádné mezery ani konce řádků mimo řetězce;
- řetězce zapsané jako `serde_json` (uvozovky, `\"`, `\\`, `\n`, `\r`, `\t`, `\b`, `\f`, ostatní řídicí znaky jako `\u00XX`, ostatní znaky přímo);
- čísla jen celá; **desetinná čísla se odmítnou** (zápis se mezi knihovnami liší);
- pole zůstávají v pořadí.

Uložení souboru s odsazením nebo v jiném pořadí klíčů podpis neporuší. **Neznámá pole** z novějších verzí se do podepsaného zápisu zahrnou, takže se nedají vynechat ani přidat bez zneplatnění podpisu.

## Certifikát `.lfcert`

Potvrzení **kořenového klíče**, že veřejný klíč patří vydavateli.

| Pole | Typ | Význam |
| --- | --- | --- |
| `format` | celé číslo | verze formátu, nyní `1`; vyšší verzi program odmítne |
| `type` | text | vždy `logicflow-certificate` |
| `id` | text | ID klíče; musí odpovídat klíči v poli `klic` |
| `algoritmus` | text, nepovinné | algoritmus klíče; výchozí a jediný známý je `ed25519`, neznámý program odmítne (rezerva pro pozdější rozšíření) |
| `klic` | text | veřejný klíč `RWQ…` |
| `jmeno` | text | jméno vydavatele (u učitele s titulem) |
| `skola` | text, nepovinné | škola nebo organizace |
| `email` | text, nepovinné | e-mail; jen se souhlasem se zveřejněním |
| `role` | text | `vydani` (podepisuje vydání a knihovny z GitHubu), `knihovna-obvodu` (online knihovna obvodů), `ucitel` |
| `platnost_od` | datum `RRRR-MM-DD` | první den platnosti |
| `platnost_do` | datum `RRRR-MM-DD` | poslední den platnosti; u učitele 3 roky |
| `podpis` | text | podpis kořenového klíče |

```json
{
  "format": 1,
  "type": "logicflow-certificate",
  "id": "E33AC04A69819E93",
  "klic": "RWTjOsBKaYGek+Lwl2RgEt6ropqKU/ZqD7nw+7y+7ICBRb/czDI1TL84",
  "jmeno": "LogicFlow – klíč vydání",
  "role": "vydani",
  "platnost_od": "2026-12-04",
  "platnost_do": "2029-12-04",
  "podpis": "untrusted comment: …\nRUQ…\ntrusted comment: …\n…"
}
```

## Seznam odvolaných klíčů `odvolane.json`

Podepsaný kořenovým klíčem, v repozitáři v `klice/odvolane.json`.

| Pole | Typ | Význam |
| --- | --- | --- |
| `format` | celé číslo | verze formátu, nyní `1` |
| `type` | text | vždy `logicflow-revocations` |
| `aktualizovano` | datum | den, k němuž je seznam aktuální; program nepřijme starší seznam než ten, který už zná |
| `klice` | pole | záznamy `{ "id": …, "datum": …, "neplatne_od": …, "duvod": … }`; `neplatne_od` je nepovinné (výchozí je `datum`), důvod je veřejný, bez osobních údajů |
| `podpis` | text | podpis kořenového klíče |

## Jak se ověřuje

1. **Certifikát:** `id` odpovídá klíči, `platnost_od` ≤ `platnost_do`, den ověření leží v platnosti a podpis sedí s některým z důvěryhodných **kořenových klíčů** (hlavní a záložní, zabudované v programu).
2. **Odvolání:** odvolaný klíč neplatí **ode dne `neplatne_od`** (výchozí je den odvolání). Podpisy z doby před tímto dnem zůstávají platné, jako v běžné PKI. Při prozrazení klíče nastaví autor `neplatne_od` na nejdřívější možný den úniku (nejdřív ale na začátek platnosti certifikátu, pak neplatí žádný podpis).
3. **Role:** role z certifikátu musí být mezi rolemi povolenými pro daný účel (například `latest.json` jen `vydani`).
4. **Podpis dat:** podpis Minisign sedí s klíčem z certifikátu, a to včetně důvěryhodného komentáře.

Den, k němuž se platnost certifikátu posuzuje, je u novinek (kontrola aktualizací) dnešek, u starších podpisů **den podpisu** z `timestamp:` v důvěryhodném komentáři. Je to tvrzení podepisujícího: uniklý klíč by si mohl datum zpětně nastavit. Proto se při prozrazení klíče `neplatne_od` nastavuje na nejdřívější možný den úniku; u běžného odvolání (odchod učitele, ztráta klíče bez úniku) to není potřeba.
