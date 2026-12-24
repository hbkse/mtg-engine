use crate::helpers::*;
use crate::ids::ELSPETH_SUNS_NEMESIS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elspeth, Sun's Nemesis: −1: Up to two target creatures you control each get +2/+1 until end of turn.
// −2: Create two 1/1 white Human Soldier creature tokens.
// −3: You gain 5 life.
// Escape—{4}{W}{W}, Exile four other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ELSPETH_SUNS_NEMESIS,
        "Elspeth, Sun's Nemesis",
        "{2}{W}{W}",
        "Elspeth",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::object(creatures_you_control()).up_to(Amount::Fixed(2))],
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("−1: Up to two target creatures you control each get +2/+1 until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("thb", token_ids::HUMAN_SOLDIER_1_1_WHITE), 2),
        )
        .with_text("−2: Create two 1/1 white Human Soldier creature tokens."),
    )
    .with_ability(
        Ability::loyalty(-3, vec![], Effect::gain_life(5)).with_text("−3: You gain 5 life."),
    )
    .with_ability(Ability::escape("{4}{W}{W}", 4))
}
