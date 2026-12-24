use crate::helpers::*;
use crate::ids::OVERWHELMING_STAMPEDE;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Overwhelming Stampede: Until end of turn, creatures you control gain trample and get +X/+X, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    // Rule 608.2h: X is computed once, as it resolves.
    let x = || Amount::Aggregate {
        over: Objects::Matching(creatures_you_control()),
        what: Aggregate::GreatestPower,
    };
    CardDefinition::sorcery(OVERWHELMING_STAMPEDE, "Overwhelming Stampede", "{3}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: x(),
                toughness: x(),
            },
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
        ]),
    )
}
