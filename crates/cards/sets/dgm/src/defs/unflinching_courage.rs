use crate::ids::UNFLINCHING_COURAGE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Unflinching Courage: Enchant creature. Enchanted creature gets +2/+2 and has trample and lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNFLINCHING_COURAGE,
        "Unflinching Courage",
        "{1}{G}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
    .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
}
