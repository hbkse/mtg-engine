use crate::ids::ONE_WITH_THE_WIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// One With the Wind: Enchant creature
// Enchanted creature gets +2/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ONE_WITH_THE_WIND,
        "One With the Wind",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
