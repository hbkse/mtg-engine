use crate::helpers::*;
use crate::ids::GUARDIANS_PLEDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;

// Guardians' Pledge: White creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GUARDIANS_PLEDGE, "Guardians' Pledge", "{1}{W}{W}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(creatures_you_control().color(Color::White)),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    )
}
