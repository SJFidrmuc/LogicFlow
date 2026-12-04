use serde_json::Value;

use crate::chyba::Chyba;

/// Název pole s podpisem; při podepisování se z dokumentu vynechává.
///
/// [en] Name of the field holding the signature; it is left out of the document when signing.
pub(crate) const POLE_PODPISU: &str = "podpis";

/// Kanonický zápis JSON: klíče objektů seřazené podle bajtů, žádné mezery, řetězce zapsané
/// stejně jako `serde_json`. Stejný dokument dá vždy stejné bajty, ať je uložený s odsazením
/// nebo bez a v jakémkoli pořadí klíčů – proto se podepisuje tento zápis.
///
/// Čísla s desetinnou částí se odmítnou (jejich zápis se mezi knihovnami liší); v souborech
/// LogicFlow se nepoužívají.
///
/// [en] Canonical JSON form: object keys sorted by bytes, no whitespace, strings written like
/// `serde_json` does. The same document always gives the same bytes, however it is indented
/// and in whatever key order – this is why this form is what gets signed.
///
/// Numbers with a fractional part are rejected (their form differs between libraries); the
/// LogicFlow files do not use them.
pub fn kanonicky(hodnota: &Value) -> Result<String, Chyba> {
    let mut vystup = String::new();
    zapis(hodnota, &mut vystup)?;
    Ok(vystup)
}

/// Kopie dokumentu bez pole `podpis` na nejvyšší úrovni – to, co se podepisuje.
///
/// [en] A copy of the document without the top-level `podpis` field – what gets signed.
pub fn bez_podpisu(hodnota: &Value) -> Value {
    let mut kopie = hodnota.clone();
    if let Value::Object(mapa) = &mut kopie {
        mapa.remove(POLE_PODPISU);
    }
    kopie
}

fn zapis(hodnota: &Value, vystup: &mut String) -> Result<(), Chyba> {
    match hodnota {
        Value::Null => vystup.push_str("null"),
        Value::Bool(b) => vystup.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if n.is_f64() {
                return Err(Chyba::NepodporovanaHodnota);
            }
            vystup.push_str(&n.to_string());
        }
        Value::String(s) => vystup.push_str(&Value::String(s.clone()).to_string()),
        Value::Array(pole) => {
            vystup.push('[');
            for (i, prvek) in pole.iter().enumerate() {
                if i > 0 {
                    vystup.push(',');
                }
                zapis(prvek, vystup)?;
            }
            vystup.push(']');
        }
        Value::Object(mapa) => {
            let mut klice: Vec<&String> = mapa.keys().collect();
            klice.sort();
            vystup.push('{');
            for (i, klic) in klice.into_iter().enumerate() {
                if i > 0 {
                    vystup.push(',');
                }
                vystup.push_str(&Value::String(klic.clone()).to_string());
                vystup.push(':');
                zapis(&mapa[klic], vystup)?;
            }
            vystup.push('}');
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn razeni_klicu_a_mezery() {
        let a: Value =
            serde_json::from_str(r#"{ "b": 1, "a": [true, null, "x"], "c": {"z": 2, "y": 1} }"#)
                .unwrap();
        let b: Value =
            serde_json::from_str(r#"{"c":{"y":1,"z":2},"a":[true,null,"x"],"b":1}"#).unwrap();
        let k = kanonicky(&a).unwrap();
        assert_eq!(k, r#"{"a":[true,null,"x"],"b":1,"c":{"y":1,"z":2}}"#);
        assert_eq!(k, kanonicky(&b).unwrap());
    }

    #[test]
    fn retezce_s_diakritikou_a_escape() {
        let v = json!({"jmeno": "Mgr. Žluťoučký \"kůň\"\n", "ř": "\u{1}"});
        let k = kanonicky(&v).unwrap();
        assert_eq!(
            k,
            "{\"jmeno\":\"Mgr. Žluťoučký \\\"kůň\\\"\\n\",\"ř\":\"\\u0001\"}"
        );
        // Zápis se dá přečíst zpět.
        // [en] The text can be read back.
        assert_eq!(serde_json::from_str::<Value>(&k).unwrap(), v);
    }

    #[test]
    fn cela_cisla_ano_desetinna_ne() {
        assert_eq!(
            kanonicky(&json!({"a": 5, "b": -3, "c": u64::MAX})).unwrap(),
            format!("{{\"a\":5,\"b\":-3,\"c\":{}}}", u64::MAX)
        );
        assert_eq!(
            kanonicky(&json!({"a": 1.5})),
            Err(Chyba::NepodporovanaHodnota)
        );
        assert_eq!(kanonicky(&json!([1.0])), Err(Chyba::NepodporovanaHodnota));
    }

    #[test]
    fn vynecha_jen_podpis_nejvyssi_urovne() {
        let v = json!({"a": 1, "podpis": "x", "vnitrni": {"podpis": "y"}});
        assert_eq!(bez_podpisu(&v), json!({"a": 1, "vnitrni": {"podpis": "y"}}));
    }
}
