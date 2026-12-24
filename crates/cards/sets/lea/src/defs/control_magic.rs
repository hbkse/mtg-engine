use crate::ids::CONTROL_MAGIC;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Control Magic: Enchant creature
// You control enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONTROL_MAGIC,
        "Control Magic",
        "{2}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
