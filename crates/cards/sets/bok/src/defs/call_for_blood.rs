use crate::helpers::*;
use crate::ids::CALL_FOR_BLOOD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Call for Blood: As an additional cost to cast this spell, sacrifice a creature.
// Target creature gets -X/-X until end of turn, where X is the sacrificed creature's power.
pub fn card() -> CardDefinition {
    let x = || {
        Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::PaidForCost,
                what: Aggregate::TotalPower,
            }),
            -1,
        )
    };
    CardDefinition::instant(CALL_FOR_BLOOD, "Call for Blood", "{4}{B}")
        .with_subtypes(&["Arcane"])
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: x(),
            },
        )
}
