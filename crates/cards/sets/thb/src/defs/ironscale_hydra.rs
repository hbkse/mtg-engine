use crate::helpers::*;
use crate::ids::IRONSCALE_HYDRA;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Ironscale Hydra: If a creature would deal combat damage to this creature, prevent that damage and put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONSCALE_HYDRA,
        "Ironscale Hydra",
        "{3}{G}{G}",
        &["Hydra"],
        5,
        5,
    )
    // Rules 615.1a / 615.5.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(true),
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: Some(ObjectFilter::creature()),
        amount: PreventionAmount::All,
        then: Some(Box::new(plus_one_counter_on(Objects::This))),
    }))
}
