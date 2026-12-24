use crate::helpers::*;
use crate::ids::BLOSSOMING_BOGBEAST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Blossoming Bogbeast: Whenever this creature attacks, you gain 2 life. Then creatures you control gain trample and get +X/+X until end of turn, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOSSOMING_BOGBEAST,
        "Blossoming Bogbeast",
        "{4}{G}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::gain_life(2),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Trample,
            ),
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::life_gained_this_turn(),
                toughness: Amount::life_gained_this_turn(),
            },
        ]))
        .with_text("Whenever this creature attacks, you gain 2 life. Then creatures you control gain trample and get +X/+X until end of turn, where X is the amount of life you gained this turn."),
    )
}
