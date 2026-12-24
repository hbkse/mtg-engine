use crate::ids::YAVIMAYAS_EMBRACE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Yavimaya's Embrace: Enchant creature
// You control enchanted creature.
// Enchanted creature gets +2/+2 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        YAVIMAYAS_EMBRACE,
        "Yavimaya's Embrace",
        "{5}{G}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
