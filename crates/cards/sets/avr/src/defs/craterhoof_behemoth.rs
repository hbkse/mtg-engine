use crate::helpers::*;
use crate::ids::CRATERHOOF_BEHEMOTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::{Haste, Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Craterhoof Behemoth: Haste
// When this creature enters, creatures you control gain trample and get +X/+X until end of turn, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRATERHOOF_BEHEMOTH,
        "Craterhoof Behemoth",
        "{5}{G}{G}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: count(creatures_you_control()),
                toughness: count(creatures_you_control()),
            },
        ]))
        .with_text("When this creature enters, creatures you control gain trample and get +X/+X until end of turn, where X is the number of creatures you control."),
    )
}
