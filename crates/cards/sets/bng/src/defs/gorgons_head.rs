use crate::ids::GORGONS_HEAD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gorgon's Head: Equipped creature has deathtouch.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GORGONS_HEAD, "Gorgon's Head", "{1}", "{2}").with_ability(
        Ability::grant(ObjectFilter::attached(), Keyword::Deathtouch),
    )
}
