use crate::helpers::*;
use crate::ids::MOONSHAKER_CAVALRY;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Moonshaker Cavalry: Flying
// When this creature enters, creatures you control gain flying and get +X/+X until end of turn, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONSHAKER_CAVALRY,
        "Moonshaker Cavalry",
        "{5}{W}{W}{W}",
        &["Spirit", "Knight"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Flying),
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: count(creatures_you_control()),
                toughness: count(creatures_you_control()),
            },
        ]))
        .with_text("When this creature enters, creatures you control gain flying and get +X/+X until end of turn, where X is the number of creatures you control."),
    )
}
