use crate::helpers::*;
use crate::ids::SIEGE_STRIKER;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Siege Striker: Double strike (This creature deals both first-strike and regular combat damage.)
// Whenever this creature attacks, you may tap any number of untapped creatures you control. This creature gets +1/+1 until end of turn for each creature tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIEGE_STRIKER,
        "Siege Striker",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[DoubleStrike])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::TapAnyNumber {
                filter: creatures_you_control(),
            }.named("tapped"),
            Effect::Pump {
                what: Objects::This,
                power: Amount::named("tapped"),
                toughness: Amount::named("tapped"),
            },
        ]))
        .with_text("Whenever this creature attacks, you may tap any number of untapped creatures you control. This creature gets +1/+1 until end of turn for each creature tapped this way."),
    )
}
