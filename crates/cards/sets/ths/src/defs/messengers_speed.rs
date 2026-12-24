use crate::ids::MESSENGERS_SPEED;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Messenger's Speed: Enchant creature
// Enchanted creature has trample and haste.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MESSENGERS_SPEED,
        "Messenger's Speed",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
