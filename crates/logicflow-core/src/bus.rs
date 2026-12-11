//! Rozdělení sběrnice na skupiny bitů (rozdělovač a slučovač).
//!
//! [en] Division of a bus into groups of bits (splitter and merger).

use crate::value::MAX_WIDTH;
use serde::{Deserialize, Serialize};

/// Nejvíc skupin, na které se sběrnice dá rozdělit (stejně jako vývodů podobvodu).
///
/// [en] The most groups a bus can be divided into (the same as pins of a subcircuit).
pub const MAX_GROUPS: usize = 32;

/// Rozdělení sběrnice o šířce 1 až 64 bitů na souvislé skupiny.
///
/// Skupiny se čtou od nejnižšího bitu: `[4, 4]` je dolní a horní půlbajt, `[1, 7]` odděluje bit 0.
/// V souboru je to seznam šířek skupin. Uvnitř je to šířka a maska hranic (bit `k` říká, že mezi
/// bity `k` a `k + 1` je hranice), takže typ zůstává malý a kopírovatelný.
///
/// [en] Division of a bus of 1 to 64 bits into contiguous groups.
///
/// Groups are read from the lowest bit: `[4, 4]` is the low and high nibble, `[1, 7]` separates
/// bit 0. In a file it is a list of group widths. Internally it is the width and a mask of
/// boundaries (bit `k` says there is a boundary between bits `k` and `k + 1`), so the type stays
/// small and copyable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<u8>", into = "Vec<u8>")]
pub struct GroupLayout {
    /// Šířka celé sběrnice.
    ///
    /// [en] Width of the whole bus.
    width: u8,
    /// Hranice mezi skupinami (jen bity pod `width - 1`).
    ///
    /// [en] Boundaries between groups (only bits below `width - 1`).
    cuts: u64,
}

/// Důvod, proč se rozdělení nedá sestavit.
///
/// [en] Why a division cannot be built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupLayoutError {
    /// Žádná skupina nebo víc než [`MAX_GROUPS`].
    ///
    /// [en] No group or more than [`MAX_GROUPS`].
    GroupCount,
    /// Skupina o šířce 0.
    ///
    /// [en] A group of width 0.
    EmptyGroup,
    /// Součet šířek přesahuje [`MAX_WIDTH`].
    ///
    /// [en] The sum of widths exceeds [`MAX_WIDTH`].
    TooWide,
}

impl std::fmt::Display for GroupLayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::GroupCount => "počet skupin / number of groups",
            Self::EmptyGroup => "skupina o šířce 0 / group of width 0",
            Self::TooWide => "sběrnice je příliš široká / bus too wide",
        })
    }
}

impl GroupLayout {
    /// Sestaví rozdělení ze šířek skupin (od nejnižšího bitu).
    ///
    /// [en] Builds a division from the group widths (from the lowest bit).
    pub fn from_widths(widths: &[u8]) -> Result<Self, GroupLayoutError> {
        if widths.is_empty() || widths.len() > MAX_GROUPS {
            return Err(GroupLayoutError::GroupCount);
        }
        let mut offset = 0u32;
        let mut cuts = 0u64;
        for (i, &w) in widths.iter().enumerate() {
            if w == 0 {
                return Err(GroupLayoutError::EmptyGroup);
            }
            if i > 0 {
                cuts |= 1u64 << (offset - 1);
            }
            offset += u32::from(w);
            if offset > u32::from(MAX_WIDTH) {
                return Err(GroupLayoutError::TooWide);
            }
        }
        Ok(Self {
            width: offset as u8,
            cuts,
        })
    }

    /// Sběrnice rozdělená na `count` stejných skupin po `each` bitech.
    ///
    /// [en] A bus divided into `count` equal groups of `each` bits.
    pub fn uniform(count: u8, each: u8) -> Result<Self, GroupLayoutError> {
        Self::from_widths(&vec![each; usize::from(count)])
    }

    /// Šířka celé sběrnice.
    ///
    /// [en] Width of the whole bus.
    pub const fn width(self) -> u8 {
        self.width
    }

    /// Počet skupin.
    ///
    /// [en] Number of groups.
    pub const fn count(self) -> usize {
        self.cuts.count_ones() as usize + 1
    }

    /// Šířky skupin od nejnižšího bitu.
    ///
    /// [en] Group widths from the lowest bit.
    pub fn widths(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.count());
        let mut start = 0u8;
        for bit in 0..self.width.saturating_sub(1) {
            if (self.cuts >> bit) & 1 == 1 {
                out.push(bit + 1 - start);
                start = bit + 1;
            }
        }
        out.push(self.width - start);
        out
    }

    /// Poloha skupin: (první bit, šířka) od nejnižší.
    ///
    /// [en] Position of the groups: (first bit, width) from the lowest.
    pub fn spans(self) -> Vec<(u8, u8)> {
        let mut start = 0u8;
        self.widths()
            .into_iter()
            .map(|w| {
                let span = (start, w);
                start += w;
                span
            })
            .collect()
    }
}

impl TryFrom<Vec<u8>> for GroupLayout {
    type Error = String;

    fn try_from(widths: Vec<u8>) -> Result<Self, String> {
        Self::from_widths(&widths).map_err(|e| e.to_string())
    }
}

impl From<GroupLayout> for Vec<u8> {
    fn from(l: GroupLayout) -> Self {
        l.widths()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_round_trip() {
        for widths in [
            vec![1],
            vec![4, 4],
            vec![1, 7],
            vec![1, 1, 1, 1],
            vec![3, 5, 8, 13, 35],
            vec![64],
            vec![1; 32],
        ] {
            let l = GroupLayout::from_widths(&widths).expect("platné rozdělení");
            assert_eq!(l.widths(), widths);
            assert_eq!(l.count(), widths.len());
            assert_eq!(
                u32::from(l.width()),
                widths.iter().map(|&w| u32::from(w)).sum::<u32>()
            );
        }
    }

    #[test]
    fn spans_follow_the_widths() {
        let l = GroupLayout::from_widths(&[1, 3, 4]).expect("platné rozdělení");
        assert_eq!(l.spans(), vec![(0, 1), (1, 3), (4, 4)]);
    }

    #[test]
    fn invalid_layouts_are_rejected() {
        assert_eq!(
            GroupLayout::from_widths(&[]),
            Err(GroupLayoutError::GroupCount)
        );
        assert_eq!(
            GroupLayout::from_widths(&[0, 4]),
            Err(GroupLayoutError::EmptyGroup)
        );
        assert_eq!(
            GroupLayout::from_widths(&[40, 25]),
            Err(GroupLayoutError::TooWide)
        );
        assert_eq!(
            GroupLayout::from_widths(&[1; 33]),
            Err(GroupLayoutError::GroupCount)
        );
    }

    #[test]
    fn serde_is_a_list_of_widths() {
        let l = GroupLayout::from_widths(&[4, 4]).expect("platné rozdělení");
        assert_eq!(serde_json::to_string(&l).expect("zápis"), "[4,4]");
        let back: GroupLayout = serde_json::from_str("[1,7]").expect("čtení");
        assert_eq!(back.widths(), vec![1, 7]);
        assert!(serde_json::from_str::<GroupLayout>("[0,3]").is_err());
        assert!(serde_json::from_str::<GroupLayout>("[]").is_err());
    }
}
