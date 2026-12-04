use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::chyba::Chyba;

/// Kalendářní den bez času a časového pásma (gregoriánský kalendář).
///
/// Knihovna nemá hodiny, takže „dnes“ jí dodává aplikace. Řazení je podle roku, měsíce
/// a dne; v textu je tvar `RRRR-MM-DD`.
///
/// [en] A calendar day without time or time zone (Gregorian calendar).
///
/// The library has no clock, so the application supplies “today”. Ordering is by year, month
/// and day; the text form is `YYYY-MM-DD`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Datum {
    rok: u16,
    mesic: u8,
    den: u8,
}

/// Počet dní v měsíci (s přestupným rokem).
///
/// [en] Number of days in a month (with the leap year).
fn dni_v_mesici(rok: u16, mesic: u8) -> u8 {
    match mesic {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if rok.is_multiple_of(4) && (!rok.is_multiple_of(100) || rok.is_multiple_of(400)) => 29,
        _ => 28,
    }
}

impl Datum {
    /// Vytvoří datum; `None`, není-li platné (rok 1–9999).
    ///
    /// [en] Creates a date; `None` if it is not valid (year 1–9999).
    pub fn nove(rok: u16, mesic: u8, den: u8) -> Option<Self> {
        let platne = (1..=9999).contains(&rok)
            && (1..=12).contains(&mesic)
            && den >= 1
            && den <= dni_v_mesici(rok, mesic);
        platne.then_some(Self { rok, mesic, den })
    }

    /// Datum z textu `RRRR-MM-DD`.
    ///
    /// [en] A date from the text `YYYY-MM-DD`.
    pub fn z_textu(text: &str) -> Option<Self> {
        let b = text.as_bytes();
        if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        let cislo = |s: &str| -> Option<u16> {
            s.bytes()
                .all(|c| c.is_ascii_digit())
                .then(|| s.parse().ok())?
        };
        let rok = cislo(text.get(0..4)?)?;
        let mesic = u8::try_from(cislo(text.get(5..7)?)?).ok()?;
        let den = u8::try_from(cislo(text.get(8..10)?)?).ok()?;
        Self::nove(rok, mesic, den)
    }

    /// Datum (podle UTC) z počtu sekund od 1. 1. 1970, například z `timestamp:` v důvěryhodném
    /// komentáři podpisu.
    ///
    /// [en] The date (UTC) from the number of seconds since 1 Jan 1970, for example from the
    /// `timestamp:` in the trusted comment of a signature.
    pub fn z_unixu(sekundy: i64) -> Option<Self> {
        // Převod dnů na občanské datum (algoritmus H. Hinnanta).
        // [en] Conversion of days to a civil date (H. Hinnant's algorithm).
        let z = sekundy.div_euclid(86_400) + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let den = u8::try_from(doy - (153 * mp + 2) / 5 + 1).ok()?;
        let mesic = u8::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).ok()?;
        let rok = yoe + era * 400 + i64::from(mesic <= 2);
        Self::nove(u16::try_from(rok).ok()?, mesic, den)
    }

    /// Stejný den o `roky` let později; 29. února v nepřestupném roce se změní na 28. února.
    ///
    /// [en] The same day `roky` years later; 29 February in a non-leap year becomes 28
    /// February.
    pub fn plus_roky(self, roky: u16) -> Option<Self> {
        let rok = self.rok.checked_add(roky)?;
        let den = self.den.min(dni_v_mesici(rok, self.mesic));
        Self::nove(rok, self.mesic, den)
    }

    /// Rok.
    ///
    /// [en] Year.
    pub fn rok(self) -> u16 {
        self.rok
    }

    /// Měsíc 1–12.
    ///
    /// [en] Month 1–12.
    pub fn mesic(self) -> u8 {
        self.mesic
    }

    /// Den v měsíci.
    ///
    /// [en] Day of the month.
    pub fn den(self) -> u8 {
        self.den
    }
}

impl fmt::Display for Datum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.rok, self.mesic, self.den)
    }
}

impl Serialize for Datum {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Datum {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        Self::z_textu(&text)
            .ok_or_else(|| serde::de::Error::custom(Chyba::NeplatneDatum(text.clone()).text("en")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_a_zpet() {
        let d = Datum::z_textu("2026-12-04").unwrap();
        assert_eq!((d.rok(), d.mesic(), d.den()), (2026, 12, 4));
        assert_eq!(d.to_string(), "2026-12-04");
    }

    #[test]
    fn neplatna_data() {
        for t in [
            "2026-13-01",
            "2026-00-10",
            "2026-02-29",
            "2026-04-31",
            "26-01-01",
            "2026-1-01",
            "2026/01/01",
            "2026-01-0a",
            "",
            "2026-01-011",
            "+026-01-01",
        ] {
            assert_eq!(Datum::z_textu(t), None, "{t}");
        }
        assert!(Datum::z_textu("2028-02-29").is_some());
        assert!(Datum::z_textu("2100-02-29").is_none());
        assert!(Datum::z_textu("2000-02-29").is_some());
    }

    #[test]
    fn razeni() {
        let a = Datum::z_textu("2026-12-31").unwrap();
        let b = Datum::z_textu("2027-01-01").unwrap();
        assert!(a < b);
    }

    #[test]
    fn z_unixu_zname_hodnoty() {
        assert_eq!(Datum::z_unixu(0), Datum::z_textu("1970-01-01"));
        assert_eq!(Datum::z_unixu(86_399), Datum::z_textu("1970-01-01"));
        assert_eq!(Datum::z_unixu(86_400), Datum::z_textu("1970-01-02"));
        assert_eq!(Datum::z_unixu(951_782_400), Datum::z_textu("2000-02-29"));
        assert_eq!(Datum::z_unixu(1_796_342_400), Datum::z_textu("2026-12-04"));
        assert_eq!(Datum::z_unixu(-1), Datum::z_textu("1969-12-31"));
    }

    #[test]
    fn prida_roky() {
        let d = Datum::z_textu("2026-12-04").unwrap();
        assert_eq!(d.plus_roky(3), Datum::z_textu("2029-12-04"));
        let p = Datum::z_textu("2028-02-29").unwrap();
        assert_eq!(p.plus_roky(3), Datum::z_textu("2031-02-28"));
        assert_eq!(p.plus_roky(4), Datum::z_textu("2032-02-29"));
    }

    #[test]
    fn serde_jako_text() {
        let d = Datum::z_textu("2026-12-04").unwrap();
        assert_eq!(serde_json::to_string(&d).unwrap(), "\"2026-12-04\"");
        assert_eq!(serde_json::from_str::<Datum>("\"2026-12-04\"").unwrap(), d);
        assert!(serde_json::from_str::<Datum>("\"2026-02-30\"").is_err());
    }
}
