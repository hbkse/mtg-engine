use crate::ids::MADCAP_SKILLS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Madcap Skills: Enchant creature
// Enchanted creature gets +3/+0 and has menace.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MADCAP_SKILLS,
        "Madcap Skills",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
}
