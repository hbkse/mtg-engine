use crate::helpers::*;
use crate::ids::PATHBREAKER_IBEX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Pathbreaker Ibex: Whenever this creature attacks, creatures you control gain trample and get +X/+X until end of turn, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X is computed once, as it resolves.
    let x = || Amount::Aggregate {
        over: Objects::Matching(creatures_you_control()),
        what: Aggregate::GreatestPower,
    };
    CardDefinition::creature(PATHBREAKER_IBEX, "Pathbreaker Ibex", "{4}{G}{G}", &["Goat"], 3, 3).with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: x(),
                toughness: x(),
            },
        ]))
        .with_text("Whenever this creature attacks, creatures you control gain trample and get +X/+X until end of turn, where X is the greatest power among creatures you control."),
    )
}
