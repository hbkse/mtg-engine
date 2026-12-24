use crate::ids::EPIC_PROPORTIONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Epic Proportions: Flash
// Enchant creature
// Enchanted creature gets +5/+5 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EPIC_PROPORTIONS,
        "Epic Proportions",
        "{4}{G}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 5, 5))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
