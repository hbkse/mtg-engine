use crate::ids::CROWD_OF_TRUE_BELIEVERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crowd of True Believers: {T}: Target creature you control that's attacking alone gets +1/+0 until end of turn. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROWD_OF_TRUE_BELIEVERS,
        "Crowd of True Believers",
        "{W}",
        &["Human", "Citizen"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().attacking_alone(),
            )],
            Effect::seq(vec![Effect::pump(0, 1, 0), Effect::gain_life(1)]),
        )
        .with_text("{T}: Target creature you control that's attacking alone gets +1/+0 until end of turn. You gain 1 life."),
    )
}
