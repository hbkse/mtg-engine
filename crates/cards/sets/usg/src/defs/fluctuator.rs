use crate::ids::FLUCTUATOR;
use mtg_engine_core::ability::{Ability, StaticAbility, WhichAbilities, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fluctuator: Cycling abilities you activate cost {2} less to activate.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FLUCTUATOR, "Fluctuator", "{2}").with_ability(Ability::Static(
        StaticAbility::ActivationCostReduction {
            sources: ObjectFilter::in_zone(FilterZone::Any),
            amount: Amount::Fixed(2),
            targeting: None,
            min_mana: 0,
            abilities: WhichAbilities::Cycling,
            activators: Some(Who::You),
        },
    ))
}
