use crate::ids::ALEXIS_CLOAK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Alexi's Cloak: Flash
// Enchant creature
// Enchanted creature has shroud.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ALEXIS_CLOAK,
        "Alexi's Cloak",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
}
