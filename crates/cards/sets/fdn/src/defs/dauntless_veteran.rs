use crate::helpers::*;
use crate::ids::DAUNTLESS_VETERAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Dauntless Veteran: Whenever this creature attacks, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUNTLESS_VETERAN,
        "Dauntless Veteran",
        "{1}{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::Matching(creatures_you_control()),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        })
        .with_text(
            "Whenever this creature attacks, creatures you control get +1/+1 until end of turn.",
        ),
    )
}
