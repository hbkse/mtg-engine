use crate::helpers::*;
use crate::ids::VICIOUS_BETRAYAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Vicious Betrayal: As an additional cost to cast this spell, sacrifice any number of creatures.
// Target creature gets +2/+2 until end of turn for each creature sacrificed this way.
pub fn card() -> CardDefinition {
    let twice = || {
        Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::PaidForCost,
                what: Aggregate::Count,
            }),
            2,
        )
    };
    CardDefinition::sorcery(VICIOUS_BETRAYAL, "Vicious Betrayal", "{3}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
            creatures_you_control(),
            0,
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: twice(),
                toughness: twice(),
            },
        )
}
