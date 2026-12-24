use crate::ids::MIND_CONTROL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mind Control: Enchant creature
// You control enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MIND_CONTROL,
        "Mind Control",
        "{3}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
