use crate::ids::SPIRIT_AWAY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spirit Away: Enchant creature
// You control enchanted creature.
// Enchanted creature gets +2/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPIRIT_AWAY,
        "Spirit Away",
        "{5}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
