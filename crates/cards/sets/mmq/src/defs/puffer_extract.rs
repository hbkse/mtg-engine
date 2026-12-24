use crate::helpers::*;
use crate::ids::PUFFER_EXTRACT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Puffer Extract: {X}, {T}: Target creature you control gets +X/+X until end of turn. Destroy it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PUFFER_EXTRACT, "Puffer Extract", "{5}").with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::X,
                    toughness: Amount::X,
                },
                // Rule 603.7c: "it" is fixed as target 0.
                at_next_end_step(Effect::Destroy(Objects::Target(0))),
            ]),
        )
        .with_text("{X}, {T}: Target creature you control gets +X/+X until end of turn. Destroy it at the beginning of the next end step."),
    )
}
