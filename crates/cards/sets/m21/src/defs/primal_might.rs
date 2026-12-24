use crate::helpers::*;
use crate::ids::PRIMAL_MIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Primal Might: Target creature you control gets +X/+X until end of turn. Then it fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRIMAL_MIGHT, "Primal Might", "{X}{G}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(opponents_creatures()).optional(),
        ],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::X,
            },
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ]),
    )
}
