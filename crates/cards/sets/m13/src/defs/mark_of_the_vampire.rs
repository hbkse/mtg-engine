use crate::ids::MARK_OF_THE_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mark of the Vampire: Enchant creature
// Enchanted creature gets +2/+2 and has lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MARK_OF_THE_VAMPIRE,
        "Mark of the Vampire",
        "{3}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
}
