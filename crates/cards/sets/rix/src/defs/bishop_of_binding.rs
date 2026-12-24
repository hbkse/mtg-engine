use crate::helpers::*;
use crate::ids::BISHOP_OF_BINDING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bishop of Binding: When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield.
// Whenever this creature attacks, target Vampire gets +X/+X until end of turn, where X is the power of the exiled card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BISHOP_OF_BINDING,
        "Bishop of Binding",
        "{3}{W}",
        &["Vampire", "Cleric"],
        1,
        1,
    )
    .with_ability(
        // Rule 610.3.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile target creature an opponent controls until this creature leaves the battlefield."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Vampire"))],
            Effect::Pump {
                what: Objects::Target(0),
                power: exiled_power(),
                toughness: exiled_power(),
            },
        )
        .with_text("Whenever this creature attacks, target Vampire gets +X/+X until end of turn, where X is the power of the exiled card."),
    )
}

fn exiled_power() -> Amount {
    Amount::Aggregate {
        over: Objects::ExiledWithThis,
        what: Aggregate::TotalPower,
    }
}
