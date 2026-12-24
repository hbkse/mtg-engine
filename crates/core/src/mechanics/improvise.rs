//! Improvise (rule 702.126): a static ability of a spell that lets
//! artifacts pay for its generic mana.
//!
//! Rule 702.126a: "For each generic mana in this spell's total cost, you may
//! tap an untapped artifact you control rather than pay that mana." The
//! artifacts are named in the payment (`AdditionalCost::Improvise`) and
//! checked and tapped by the engine's tap-to-pay machinery
//! (`engine::tap_to_pay`, shared with convoke and waterbend). Rule
//! 702.126b: it isn't an additional or alternative cost and applies only
//! once the total cost is determined. Rule 702.126c: several instances are
//! redundant (it's a `Keyword`). A granted improvise ("noncreature spells
//! you cast have improvise", 610.5) counts: the engine reads the spell's
//! abilities as it's cast.

use crate::ability::{Ability, Keyword};

impl Ability {
    /// Improvise (rule 702.126a).
    pub fn improvise() -> Ability {
        Ability::Keyword(Keyword::Improvise)
    }
}
