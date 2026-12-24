use crate::helpers::*;
use crate::ids::FERVOR;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;

// Fervor: Creatures you control have haste. (They can attack and {T} as soon as they come under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FERVOR, "Fervor", "{2}{R}")
        .with_ability(Ability::grant(creatures_you_control(), Haste))
}
