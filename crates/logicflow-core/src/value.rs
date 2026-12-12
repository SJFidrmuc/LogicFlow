//! Logické hodnoty signálu.
//!
//! Simulátor pracuje se čtyřmi hodnotami, aby uměl ukázat i neurčité stavy
//! a kolize na sběrnici:
//!
//! | Hodnota | Význam |
//! |---------|--------|
//! | `0`     | logická nula |
//! | `1`     | logická jednička |
//! | `X`     | neurčitá hodnota (neinicializováno, kolize dvou budičů) |
//! | `Z`     | vysoká impedance (odpojený třístavový výstup) |
//!
//! [en] Logic values of a signal.
//!
//! The simulator works with four values so that it can also show undefined
//! states and bus conflicts:
//!
//! | Value | Meaning |
//! |-------|---------|
//! | `0`   | logic zero |
//! | `1`   | logic one |
//! | `X`   | undefined value (uninitialised, conflict of two drivers) |
//! | `Z`   | high impedance (disconnected tri-state output) |

use serde::{Deserialize, Serialize};
use std::fmt;

/// Hodnota jednoho vodiče.
///
/// [en] Value of a single wire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogicValue {
    /// Logická nula.
    ///
    /// [en] Logic zero.
    Zero,
    /// Logická jednička.
    ///
    /// [en] Logic one.
    One,
    /// Neurčitá hodnota (neinicializováno, kolize).
    ///
    /// [en] Undefined value (uninitialised, conflict).
    #[default]
    X,
    /// Vysoká impedance (nepřipojeno).
    ///
    /// [en] High impedance (not connected).
    Z,
}

impl LogicValue {
    /// Převede `bool` na `0` nebo `1`.
    ///
    /// [en] Converts a `bool` to `0` or `1`.
    pub const fn from_bool(b: bool) -> Self {
        if b { Self::One } else { Self::Zero }
    }

    /// Vrací `Some(bool)` pro `0` a `1`, jinak `None`.
    ///
    /// [en] Returns `Some(bool)` for `0` and `1`, otherwise `None`.
    pub const fn to_bool(self) -> Option<bool> {
        match self {
            Self::Zero => Some(false),
            Self::One => Some(true),
            Self::X | Self::Z => None,
        }
    }

    /// Hodnota tak, jak ji vidí vstup hradla: `Z` na vstupu se chová jako `X`.
    ///
    /// [en] The value as a gate input sees it: `Z` on an input behaves like `X`.
    pub const fn as_input(self) -> Self {
        match self {
            Self::Z => Self::X,
            v => v,
        }
    }

    /// Negace (NOT).
    ///
    /// [en] Negation (NOT).
    #[allow(clippy::should_implement_trait)]
    pub const fn not(self) -> Self {
        match self.as_input() {
            Self::Zero => Self::One,
            Self::One => Self::Zero,
            _ => Self::X,
        }
    }

    /// Logický součin dvou hodnot. `0` vyhrává i nad `X`.
    ///
    /// [en] Logical AND of two values. `0` wins even over `X`.
    pub const fn and(self, other: Self) -> Self {
        match (self.as_input(), other.as_input()) {
            (Self::Zero, _) | (_, Self::Zero) => Self::Zero,
            (Self::One, Self::One) => Self::One,
            _ => Self::X,
        }
    }

    /// Logický součet dvou hodnot. `1` vyhrává i nad `X`.
    ///
    /// [en] Logical OR of two values. `1` wins even over `X`.
    pub const fn or(self, other: Self) -> Self {
        match (self.as_input(), other.as_input()) {
            (Self::One, _) | (_, Self::One) => Self::One,
            (Self::Zero, Self::Zero) => Self::Zero,
            _ => Self::X,
        }
    }

    /// Nonekvivalence (XOR).
    ///
    /// [en] Exclusive OR (XOR).
    pub const fn xor(self, other: Self) -> Self {
        match (self.to_bool(), other.to_bool()) {
            (Some(a), Some(b)) => Self::from_bool(a ^ b),
            _ => Self::X,
        }
    }

    /// Výsledná hodnota vodiče, na který je připojeno více budičů.
    ///
    /// `Z` ustoupí jakékoli jiné hodnotě, dvě různé hodnoty `0`/`1` dají `X` (kolize).
    ///
    /// [en] Resulting value of a wire driven by several drivers.
    ///
    /// `Z` yields to any other value, two different values `0`/`1` give `X` (conflict).
    pub const fn resolve(self, other: Self) -> Self {
        match (self, other) {
            (Self::Z, v) | (v, Self::Z) => v,
            (Self::Zero, Self::Zero) => Self::Zero,
            (Self::One, Self::One) => Self::One,
            _ => Self::X,
        }
    }

    /// Znak pro zobrazení v pravdivostní tabulce a časovém diagramu.
    ///
    /// [en] Character shown in the truth table and the timing diagram.
    pub const fn symbol(self) -> char {
        match self {
            Self::Zero => '0',
            Self::One => '1',
            Self::X => 'X',
            Self::Z => 'Z',
        }
    }
}

/// Největší podporovaná šířka signálu (počet bitů).
///
/// [en] Largest supported signal width (number of bits).
pub const MAX_WIDTH: u8 = 64;

/// Vektorová hodnota signálu: 1 až 64 bitů, každý ve čtyřech stavech jako [`LogicValue`].
///
/// Bity jsou uložené ve dvou maskách: `val` a `flag`. Dvojice (flag, val) kóduje bit takto:
/// 00 = 0, 01 = 1, 10 = Z, 11 = X. Nepoužité horní bity jsou vždy nulové (kanonický tvar), takže
/// odvozené porovnání `==` je správné. Šířka 1 se chová přesně jako [`LogicValue`]; v etapě E2
/// verze 0.5 je `Signal` jen vnitřní úložiště simulátoru a veřejné rozhraní zůstává skalární.
///
/// [en] Vector signal value: 1 to 64 bits, each in four states like [`LogicValue`].
///
/// The bits are stored in two masks, `val` and `flag`. The pair (flag, val) encodes a bit as:
/// 00 = 0, 01 = 1, 10 = Z, 11 = X. Unused high bits are always zero (canonical form), so the
/// derived `==` is correct. Width 1 behaves exactly like [`LogicValue`]; in stage E2 of version
/// 0.5 `Signal` is only the internal storage of the simulator and the public interface stays
/// scalar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Signal {
    /// Šířka v bitech (1 až [`MAX_WIDTH`]).
    ///
    /// [en] Width in bits (1 to [`MAX_WIDTH`]).
    width: u8,
    /// Hodnotové bity.
    ///
    /// [en] Value bits.
    val: u64,
    /// Příznakové bity (Z a X).
    ///
    /// [en] Flag bits (Z and X).
    flag: u64,
}

impl Default for Signal {
    /// Neurčená hodnota šířky 1 (jako výchozí [`LogicValue`]).
    ///
    /// [en] Undefined value of width 1 (like the default [`LogicValue`]).
    fn default() -> Self {
        Self::all(1, LogicValue::X)
    }
}

impl From<LogicValue> for Signal {
    fn from(v: LogicValue) -> Self {
        Self::all(1, v)
    }
}

impl Signal {
    /// Maska použitých bitů dané šířky.
    ///
    /// [en] Mask of the used bits of the given width.
    const fn mask(width: u8) -> u64 {
        if width >= MAX_WIDTH {
            u64::MAX
        } else {
            (1u64 << width) - 1
        }
    }

    /// Sestaví hodnotu ze tří disjunktních masek bitů ve stavu 0, 1 a Z; ostatní použité bity
    /// jsou X. Tím je zaručen kanonický tvar.
    ///
    /// [en] Builds a value from three disjoint masks of bits in state 0, 1 and Z; the other used
    /// bits are X. This guarantees the canonical form.
    const fn from_classes(width: u8, m0: u64, m1: u64, mz: u64) -> Self {
        let mask = Self::mask(width);
        let mx = mask & !(m0 | m1 | mz);
        Self {
            width,
            val: (m1 | mx) & mask,
            flag: (mz | mx) & mask,
        }
    }

    /// Všechny bity ve stejném stavu.
    ///
    /// Šířka mimo 1 až [`MAX_WIDTH`] je chyba programu.
    ///
    /// [en] All bits in the same state.
    ///
    /// A width outside 1 to [`MAX_WIDTH`] is a programming error.
    pub const fn all(width: u8, v: LogicValue) -> Self {
        assert!(
            width >= 1 && width <= MAX_WIDTH,
            "šířka signálu / signal width"
        );
        let mask = Self::mask(width);
        match v {
            LogicValue::Zero => Self::from_classes(width, mask, 0, 0),
            LogicValue::One => Self::from_classes(width, 0, mask, 0),
            LogicValue::Z => Self::from_classes(width, 0, 0, mask),
            LogicValue::X => Self::from_classes(width, 0, 0, 0),
        }
    }

    /// Signál dané šířky ze zadaného čísla (bity nad šířkou se zahodí), všechny bity určité.
    ///
    /// [en] A signal of the given width from a number (bits above the width are dropped), all
    /// bits defined.
    pub const fn from_value(width: u8, value: u64) -> Self {
        assert!(
            width >= 1 && width <= MAX_WIDTH,
            "šířka signálu / signal width"
        );
        let mask = Self::mask(width);
        let m1 = value & mask;
        Self::from_classes(width, mask & !m1, m1, 0)
    }

    /// Číselná hodnota, jsou-li všechny bity určité (0 nebo 1); jinak `None`.
    ///
    /// [en] The numeric value if all bits are defined (0 or 1); otherwise `None`.
    pub const fn to_value(self) -> Option<u64> {
        if self.flag == 0 { Some(self.val) } else { None }
    }

    /// Šířka v bitech.
    ///
    /// [en] Width in bits.
    pub const fn width(self) -> u8 {
        self.width
    }

    /// Stav bitu `i` (0 = nejnižší). Bit mimo šířku je chyba programu.
    ///
    /// [en] State of bit `i` (0 = lowest). A bit outside the width is a programming error.
    pub const fn bit(self, i: u8) -> LogicValue {
        assert!(i < self.width, "bit mimo šířku / bit outside the width");
        match ((self.flag >> i) & 1, (self.val >> i) & 1) {
            (0, 0) => LogicValue::Zero,
            (0, _) => LogicValue::One,
            (_, 0) => LogicValue::Z,
            _ => LogicValue::X,
        }
    }

    /// Hodnota jednobitového signálu. U širšího signálu je to chyba programu.
    ///
    /// [en] Value of a one-bit signal. For a wider signal it is a programming error.
    pub const fn scalar(self) -> LogicValue {
        assert!(
            self.width == 1,
            "signál není jednobitový / signal is not one bit"
        );
        self.bit(0)
    }

    /// Hodnota jednobitového signálu; širší signál se pro skalární rozhraní čte jako X.
    ///
    /// [en] Value of a one-bit signal; a wider signal reads as X for the scalar interface.
    pub const fn scalar_or_x(self) -> LogicValue {
        if self.width == 1 {
            self.bit(0)
        } else {
            LogicValue::X
        }
    }

    /// Hodnota v šestnáctkové soustavě od nejvyšší číslice (jedna číslice na čtveřici bitů).
    ///
    /// Čtveřice s neurčitými bity se píše `X`, čtveřice samých Z se píše `Z`.
    ///
    /// [en] The value in hexadecimal from the highest digit (one digit per four bits).
    ///
    /// A group with undefined bits is written `X`, a group of only Z is written `Z`.
    pub fn hex(self) -> String {
        let digits = usize::from(self.width).div_ceil(4);
        (0..digits)
            .rev()
            .map(|d| {
                let low = (d * 4) as u8;
                let n = (self.width - low).min(4);
                let mut value = 0u32;
                let (mut zs, mut xs) = (0, 0);
                for k in 0..n {
                    match self.bit(low + k) {
                        LogicValue::Zero => {}
                        LogicValue::One => value |= 1 << k,
                        LogicValue::Z => zs += 1,
                        LogicValue::X => xs += 1,
                    }
                }
                if xs == 0 && zs == 0 {
                    char::from_digit(value, 16).map_or('?', |c| c.to_ascii_uppercase())
                } else if xs == 0 && zs == n {
                    'Z'
                } else {
                    'X'
                }
            })
            .collect()
    }

    /// Jedna hodnota, kterou se signál obarví: shodné bity dají tu hodnotu, jinak X (je-li
    /// některý bit neurčitý), Z (smíšené Z a čísla), nebo 1 (smíšené 0 a 1).
    ///
    /// [en] The single value that colours the signal: equal bits give that value, otherwise X (if
    /// any bit is undefined), Z (Z mixed with numbers), or 1 (0 and 1 mixed).
    pub fn tint(self) -> LogicValue {
        let first = self.bit(0);
        if (1..self.width).all(|i| self.bit(i) == first) {
            return first;
        }
        let any = |v| (0..self.width).any(|i| self.bit(i) == v);
        if any(LogicValue::X) {
            LogicValue::X
        } else if any(LogicValue::Z) {
            LogicValue::Z
        } else {
            LogicValue::One
        }
    }

    /// Úsek `width` bitů od bitu `offset` jako samostatný signál (bit `offset` se stane bitem 0).
    ///
    /// Úsek mimo signál je chyba programu.
    ///
    /// [en] A run of `width` bits from bit `offset` as a separate signal (bit `offset` becomes
    /// bit 0).
    ///
    /// A run outside the signal is a programming error.
    pub const fn slice(self, offset: u8, width: u8) -> Self {
        assert!(
            width >= 1 && offset as u16 + width as u16 <= self.width as u16,
            "úsek mimo signál / run outside the signal"
        );
        let mask = Self::mask(width);
        Self {
            width,
            val: (self.val >> offset) & mask,
            flag: (self.flag >> offset) & mask,
        }
    }

    /// Spojí dva signály: `self` tvoří nižší bity, `high` vyšší. Součet šířek smí být nejvýš
    /// [`MAX_WIDTH`].
    ///
    /// [en] Joins two signals: `self` forms the lower bits and `high` the upper ones. The sum of
    /// the widths may be at most [`MAX_WIDTH`].
    pub const fn join(self, high: Self) -> Self {
        let width = self.width as u16 + high.width as u16;
        assert!(
            width <= MAX_WIDTH as u16,
            "signál je příliš široký / signal too wide"
        );
        Self {
            width: width as u8,
            val: self.val | (high.val << self.width),
            flag: self.flag | (high.flag << self.width),
        }
    }

    /// Maska bitů ve stavu 0, 1 a Z.
    ///
    /// [en] Masks of the bits in state 0, 1 and Z.
    pub(crate) const fn classes(self) -> (u64, u64, u64) {
        let mask = Self::mask(self.width);
        (
            mask & !self.flag & !self.val,
            !self.flag & self.val,
            self.flag & !self.val,
        )
    }

    /// Vstup hradla: Z se čte jako X (po bitech).
    ///
    /// [en] Gate input: Z is read as X (per bit).
    pub const fn as_input(self) -> Self {
        Self {
            width: self.width,
            val: self.val | self.flag,
            flag: self.flag,
        }
    }

    /// Negace po bitech.
    ///
    /// [en] Bitwise NOT.
    #[allow(clippy::should_implement_trait)]
    pub const fn not(self) -> Self {
        let (m0, m1, _) = self.classes();
        Self::from_classes(self.width, m1, m0, 0)
    }

    /// Součin po bitech (nula je dominantní).
    ///
    /// [en] Bitwise AND (zero dominates).
    pub const fn and(self, other: Self) -> Self {
        debug_assert!(self.width == other.width);
        let (a0, a1, _) = self.classes();
        let (b0, b1, _) = other.classes();
        Self::from_classes(self.width, a0 | b0, a1 & b1, 0)
    }

    /// Součet po bitech (jednička je dominantní).
    ///
    /// [en] Bitwise OR (one dominates).
    pub const fn or(self, other: Self) -> Self {
        debug_assert!(self.width == other.width);
        let (a0, a1, _) = self.classes();
        let (b0, b1, _) = other.classes();
        Self::from_classes(self.width, a0 & b0, a1 | b1, 0)
    }

    /// Výlučný součet po bitech (neurčitý vstup dává X).
    ///
    /// [en] Bitwise XOR (an undefined input gives X).
    pub const fn xor(self, other: Self) -> Self {
        debug_assert!(self.width == other.width);
        let (a0, a1, _) = self.classes();
        let (b0, b1, _) = other.classes();
        Self::from_classes(self.width, (a0 & b0) | (a1 & b1), (a0 & b1) | (a1 & b0), 0)
    }

    /// Spojení dvou budičů téže sítě po bitech (Z ustoupí, shoda drží, rozpor dává X).
    ///
    /// [en] Joining two drivers of the same net per bit (Z yields, agreement holds, conflict
    /// gives X).
    pub const fn resolve(self, other: Self) -> Self {
        debug_assert!(self.width == other.width);
        let (a0, a1, az) = self.classes();
        let (b0, b1, bz) = other.classes();
        Self::from_classes(
            self.width,
            (a0 & (b0 | bz)) | (az & b0),
            (a1 & (b1 | bz)) | (az & b1),
            az & bz,
        )
    }
}

impl From<bool> for LogicValue {
    fn from(b: bool) -> Self {
        Self::from_bool(b)
    }
}

impl fmt::Display for LogicValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol())
    }
}

#[cfg(test)]
mod tests {
    use super::LogicValue::{self, *};

    const ALL: [LogicValue; 4] = [Zero, One, X, Z];

    #[test]
    fn and_truth_table() {
        assert_eq!(Zero.and(Zero), Zero);
        assert_eq!(Zero.and(One), Zero);
        assert_eq!(One.and(Zero), Zero);
        assert_eq!(One.and(One), One);
        // Nula je dominantní i nad neurčitou hodnotou.
        // [en] Zero dominates even over an undefined value.
        assert_eq!(Zero.and(X), Zero);
        assert_eq!(One.and(X), X);
        assert_eq!(One.and(Z), X);
    }

    #[test]
    fn or_truth_table() {
        assert_eq!(Zero.or(Zero), Zero);
        assert_eq!(Zero.or(One), One);
        assert_eq!(One.or(Zero), One);
        assert_eq!(One.or(One), One);
        assert_eq!(One.or(X), One);
        assert_eq!(Zero.or(X), X);
    }

    #[test]
    fn xor_and_not() {
        assert_eq!(Zero.xor(One), One);
        assert_eq!(One.xor(One), Zero);
        assert_eq!(One.xor(X), X);
        assert_eq!(Zero.not(), One);
        assert_eq!(One.not(), Zero);
        assert_eq!(Z.not(), X);
    }

    #[test]
    fn resolve_bus() {
        assert_eq!(Z.resolve(One), One);
        assert_eq!(Zero.resolve(Z), Zero);
        assert_eq!(Z.resolve(Z), Z);
        assert_eq!(Zero.resolve(One), X, "kolize dvou budičů");
        for v in ALL {
            assert_eq!(v.resolve(Z), v);
            assert_eq!(v.resolve(v), v);
        }
    }

    #[test]
    fn operations_are_commutative() {
        for a in ALL {
            for b in ALL {
                assert_eq!(a.and(b), b.and(a));
                assert_eq!(a.or(b), b.or(a));
                assert_eq!(a.xor(b), b.xor(a));
                assert_eq!(a.resolve(b), b.resolve(a));
            }
        }
    }
}

#[cfg(test)]
mod signal_tests {
    use super::{LogicValue, MAX_WIDTH, Signal};
    use LogicValue::*;

    const ALL: [LogicValue; 4] = [Zero, One, X, Z];

    #[test]
    fn default_is_unknown_width_one() {
        assert_eq!(Signal::default(), Signal::from(X));
        assert_eq!(Signal::default().width(), 1);
        assert_eq!(Signal::default().scalar(), LogicValue::default());
    }

    #[test]
    fn width_one_matches_logic_value_exhaustively() {
        for a in ALL {
            let sa = Signal::from(a);
            assert_eq!(sa.scalar(), a);
            assert_eq!(sa.as_input().scalar(), a.as_input());
            assert_eq!(sa.not().scalar(), a.not());
            for b in ALL {
                let sb = Signal::from(b);
                assert_eq!(sa.and(sb).scalar(), a.and(b), "and {a:?} {b:?}");
                assert_eq!(sa.or(sb).scalar(), a.or(b), "or {a:?} {b:?}");
                assert_eq!(sa.xor(sb).scalar(), a.xor(b), "xor {a:?} {b:?}");
                assert_eq!(sa.resolve(sb).scalar(), a.resolve(b), "resolve {a:?} {b:?}");
                // Výsledek je vždy kanonický, takže `==` odpovídá hodnotě.
                // [en] The result is always canonical, so `==` matches the value.
                assert_eq!(sa.and(sb), Signal::from(a.and(b)));
                assert_eq!(sa.resolve(sb), Signal::from(a.resolve(b)));
            }
        }
    }

    /// Pseudonáhodný bit stavu pro bit `i` vzorku `n`.
    ///
    /// [en] Pseudo-random state for bit `i` of sample `n`.
    fn stav(n: u64, i: u8) -> LogicValue {
        let h = n
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(u64::from(i).wrapping_mul(1_442_695_040_888_963_407))
            .rotate_left(29)
            .wrapping_mul(0x9e37_79b9_7f4a_7c15);
        ALL[(h >> 60) as usize & 3]
    }

    fn sestav(width: u8, n: u64) -> Signal {
        // Přes ostatní operace se nedá sestavit po bitech, proto přímo z masek.
        // [en] Per-bit assembly is not possible through the other operations, so use masks directly.
        let (mut m0, mut m1, mut mz) = (0u64, 0u64, 0u64);
        for i in 0..width {
            match stav(n, i) {
                Zero => m0 |= 1 << i,
                One => m1 |= 1 << i,
                Z => mz |= 1 << i,
                X => {}
            }
        }
        Signal::from_classes(width, m0, m1, mz)
    }

    #[test]
    fn wide_values_work_per_bit() {
        for width in [1, 2, 7, 8, 31, 32, 33, 63, MAX_WIDTH] {
            for n in 0..200u64 {
                let (a, b) = (sestav(width, n), sestav(width, n ^ 0xabcd_ef01));
                for i in 0..width {
                    let (x, y) = (a.bit(i), b.bit(i));
                    assert_eq!(x, stav(n, i));
                    assert_eq!(a.not().bit(i), x.not());
                    assert_eq!(a.as_input().bit(i), x.as_input());
                    assert_eq!(a.and(b).bit(i), x.and(y));
                    assert_eq!(a.or(b).bit(i), x.or(y));
                    assert_eq!(a.xor(b).bit(i), x.xor(y));
                    assert_eq!(a.resolve(b).bit(i), x.resolve(y));
                }
                // Kanonický tvar: dvojí negace vrací rovnost podle `==`.
                // [en] Canonical form: double negation gives equality by `==`.
                assert_eq!(a.as_input().not().not(), a.as_input());
            }
        }
    }

    #[test]
    fn hex_and_tint() {
        let v = Signal::all(8, LogicValue::Zero);
        assert_eq!(v.hex(), "00");
        assert_eq!(v.tint(), LogicValue::Zero);
        let v = Signal::all(8, LogicValue::One);
        assert_eq!(v.hex(), "FF");
        let v = Signal::all(6, LogicValue::One);
        assert_eq!(v.hex(), "3F");
        let lo = Signal::all(4, LogicValue::One);
        let hi = Signal::all(4, LogicValue::Z);
        assert_eq!(lo.join(hi).hex(), "ZF");
        assert_eq!(lo.join(hi).tint(), LogicValue::Z);
        let x = Signal::all(1, LogicValue::X);
        assert_eq!(lo.join(x).hex(), "XF");
        assert_eq!(lo.join(x).tint(), LogicValue::X);
        let mixed = Signal::all(1, LogicValue::One).join(Signal::all(1, LogicValue::Zero));
        assert_eq!(mixed.hex(), "1");
        assert_eq!(mixed.tint(), LogicValue::One);
    }

    #[test]
    fn slice_and_join_are_inverse() {
        for width in [2, 7, 8, 33, 63, MAX_WIDTH] {
            for n in 0..100u64 {
                let a = sestav(width, n);
                for cut in 1..width {
                    let low = a.slice(0, cut);
                    let high = a.slice(cut, width - cut);
                    assert_eq!(low.width(), cut);
                    assert_eq!(high.width(), width - cut);
                    assert_eq!(low.join(high), a, "width {width} cut {cut}");
                    for i in 0..cut {
                        assert_eq!(low.bit(i), a.bit(i));
                    }
                    for i in 0..width - cut {
                        assert_eq!(high.bit(i), a.bit(cut + i));
                    }
                }
            }
        }
    }

    #[test]
    fn all_fills_only_used_bits() {
        for width in [1, 5, 63, MAX_WIDTH] {
            for v in ALL {
                let s = Signal::all(width, v);
                assert_eq!(s.width(), width);
                for i in 0..width {
                    assert_eq!(s.bit(i), v);
                }
                assert_eq!(s.not().not().as_input(), s.as_input().not().not());
            }
        }
        // Dvě hodnoty stejného obsahu jsou si rovné i na plné šířce.
        // [en] Two values of the same content are equal even at full width.
        assert_eq!(
            Signal::all(MAX_WIDTH, X),
            Signal::all(MAX_WIDTH, One).xor(Signal::all(MAX_WIDTH, Z))
        );
    }

    #[test]
    fn size_stays_small() {
        // Hlídá nechtěné zvětšení úložiště (Raspberry Pi).
        // [en] Guards against an unintended growth of the storage (Raspberry Pi).
        assert!(std::mem::size_of::<Signal>() <= 24);
    }
}
