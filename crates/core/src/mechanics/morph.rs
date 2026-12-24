//! Morph and megamorph (rule 702.37): the keyword ([`Ability::morph`],
//! [`Ability::megamorph`]); casting the card face down for {3} and turning
//! it face up for its morph cost are rule 708's (`mechanics::face_down`).
//!
//! - 702.37a / 702.37c-d: the card may be cast face down, a 2/2 creature
//!   with no text, name, subtypes or mana cost, for {3}
//!   (`AlternativeCost::Morph`), from any zone it could be cast from.
//! - 702.37b: a megamorph cost is a morph cost; turned face up for it, the
//!   permanent gets a +1/+1 counter.
//! - 702.37e: its controller may turn it face up any time they have
//!   priority, a special action, by paying its morph cost
//!   (`GameAction::TurnFaceUp` with `AlternativeCost::Morph`).
//! - 702.37g: see rule 708.

use crate::ability::Ability;
use crate::mana::ManaCost;

impl Ability {
    /// Morph [cost] (rule 702.37a).
    pub fn morph(cost: &str) -> Ability {
        Ability::Morph {
            cost: ManaCost::parse(cost).expect("bad morph cost"),
            mega: false,
            reveal: None,
            costs: vec![],
        }
    }

    /// "Morph—Reveal a [filter] card in your hand" (rules 702.37a,
    /// 701.20a): a morph cost that is only revealing a card.
    pub fn morph_reveal(filter: crate::target::ObjectFilter) -> Ability {
        Ability::Morph {
            cost: ManaCost::parse("{0}").expect("zero"),
            mega: false,
            reveal: Some(filter),
            costs: vec![],
        }
    }

    /// "Morph—[costs]" (rules 702.37a, 118.3): a morph cost of other
    /// costs than mana ("Morph—Discard a card."), a `Cost::Mana` among them
    /// paid as its mana.
    pub fn morph_with(costs: Vec<crate::ability::Cost>) -> Ability {
        let mut mana = ManaCost::parse("{0}").expect("zero");
        let mut others = vec![];
        for c in costs {
            match c {
                crate::ability::Cost::Mana(m) => mana = m,
                other => others.push(other),
            }
        }
        Ability::Morph {
            cost: mana,
            mega: false,
            reveal: None,
            costs: others,
        }
    }

    /// Megamorph [cost] (rule 702.37b).
    pub fn megamorph(cost: &str) -> Ability {
        Ability::Morph {
            cost: ManaCost::parse(cost).expect("bad megamorph cost"),
            mega: true,
            reveal: None,
            costs: vec![],
        }
    }
}
