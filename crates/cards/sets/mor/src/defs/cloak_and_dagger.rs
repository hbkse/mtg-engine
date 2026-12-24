use crate::helpers::*;
use crate::ids::CLOAK_AND_DAGGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Cloak and Dagger: Equipped creature gets +2/+0 and has shroud. (It can't be the target of spells or abilities.)
// Whenever a Rogue creature enters, you may attach this Equipment to it.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CLOAK_AND_DAGGER, "Cloak and Dagger", "{2}", "{3}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Rogue", "Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
        .with_ability(attach_on_enters("Rogue"))
}
