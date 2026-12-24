use crate::ids::DIPLOMATIC_IMMUNITY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Diplomatic Immunity: Enchant creature
// Shroud (A permanent with shroud can't be the target of spells or abilities.)
// Enchanted creature has shroud.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DIPLOMATIC_IMMUNITY,
        "Diplomatic Immunity",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Shroud])
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
}
