use crate::helpers::*;
use crate::ids::EARDRUM_RATTLER;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Eardrum Rattler: {1}, {T}: Another target creature you control with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARDRUM_RATTLER,
        "Eardrum Rattler",
        "{1}{R}",
        &["Human", "Bard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                creatures_you_control().other().max_power(2),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{1}, {T}: Another target creature you control with power 2 or less can't be blocked this turn."),
    )
}
