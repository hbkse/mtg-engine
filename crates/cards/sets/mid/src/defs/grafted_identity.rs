use crate::helpers::*;
use crate::ids::GRAFTED_IDENTITY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Grafted Identity: As an additional cost to cast this spell, sacrifice a creature.
// Enchant creature
// You control enchanted creature.
// Enchanted creature gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GRAFTED_IDENTITY,
        "Grafted Identity",
        "{2}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
        creatures_you_control(),
    )))
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
}
