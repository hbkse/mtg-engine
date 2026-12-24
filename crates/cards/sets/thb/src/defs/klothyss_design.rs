use crate::helpers::*;
use crate::ids::KLOTHYSS_DESIGN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;

// Klothys's Design: Creatures you control get +X/+X until end of turn, where X is your devotion to green.
pub fn card() -> CardDefinition {
    let devotion = || Amount::Devotion(vec![Color::Green]);
    CardDefinition::sorcery(KLOTHYSS_DESIGN, "Klothys's Design", "{5}{G}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(creatures_you_control()),
            power: devotion(),
            toughness: devotion(),
        },
    )
}
