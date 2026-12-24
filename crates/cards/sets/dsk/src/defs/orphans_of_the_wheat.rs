use crate::helpers::*;
use crate::ids::ORPHANS_OF_THE_WHEAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Orphans of the Wheat: Whenever this creature attacks, tap any number of untapped creatures you control. This creature gets +1/+1 until end of turn for each creature tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORPHANS_OF_THE_WHEAT,
        "Orphans of the Wheat",
        "{1}{W}",
        &["Human"],
        2,
        1,
    )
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
        .with_text("Whenever this creature attacks, tap any number of untapped creatures you control. This creature gets +1/+1 until end of turn for each creature tapped this way."),
    )
}
