use crate::ids::KITCHEN_IMP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Kitchen Imp: Flying, haste
// Madness {B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KITCHEN_IMP, "Kitchen Imp", "{3}{B}", &["Imp"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(Ability::madness("{B}"))
}
