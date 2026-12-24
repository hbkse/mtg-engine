use crate::ids::DESERTERS_DISCIPLE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deserter's Disciple: {T}: Another target creature you control with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESERTERS_DISCIPLE,
        "Deserter's Disciple",
        "{1}{R}",
        &["Human", "Rebel", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().max_power(2).other(),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{T}: Another target creature you control with power 2 or less can't be blocked this turn."),
    )
}
